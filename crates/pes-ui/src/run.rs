//! Executes flow files against a running app: browser steps over DevTools, HTTP steps directly.

use crate::{session, Page};
use anyhow::{bail, Context, Result};
use pes_core::flow::{Flow, Step};
use std::collections::BTreeMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const TIMEOUT: Duration = Duration::from_secs(30);

/// Why a flow failed, pointing at the step.
#[derive(Debug)]
pub struct Failure {
    pub line: usize,
    pub step: String,
    pub reason: String,
}

pub fn run_flow(flow: &Flow, base: &str) -> Result<(), Failure> {
    let base = base.trim_end_matches('/');
    if flow.is_http() {
        run_http(flow, base)
    } else {
        run_browser(flow, base)
    }
}

fn failed(line: usize, step: &str, error: &anyhow::Error) -> Failure {
    Failure { line, step: step.to_string(), reason: format!("{error:#}") }
}

/// Replace `${name}` with a saved variable or an environment variable.
fn expand(variables: &BTreeMap<String, String>, text: &str) -> Result<String> {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once("${") {
        let (name, tail) = after.split_once('}').context("`${` without a closing `}`")?;
        let from_environment = || std::env::var(name).ok().filter(|value| !value.is_empty());
        let value = variables.get(name).cloned().or_else(from_environment);
        out.push_str(before);
        out.push_str(&value.with_context(|| format!("`{name}` is not set: export it before running the flows"))?);
        rest = tail;
    }
    out.push_str(rest);
    Ok(out)
}

/// `${unique}` differs on every run, so a flow cannot pass on data left by an earlier one.
fn initial_variables() -> BTreeMap<String, String> {
    let millis = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis());
    BTreeMap::from([("unique".to_string(), millis.to_string())])
}

fn browser_step(page: &mut Page, base: &str, variables: &BTreeMap<String, String>, step: &Step) -> Result<()> {
    let value = |text: &str| expand(variables, text);
    match step {
        Step::Open(path) => page.open(&format!("{base}{}", value(path)?)),
        Step::Fill { field, text, enter } => page.fill(&value(field)?, &value(text)?, *enter),
        Step::Click(target) => page.click(&value(target)?),
        Step::Expect(text) => page.expect(&value(text)?),
        Step::Absent(text) => page.absent(&value(text)?),
        Step::Checked(target) => page.checked(&value(target)?),
        _ => bail!("not a browser step"),
    }
}

fn run_browser(flow: &Flow, base: &str) -> Result<(), Failure> {
    let open = |route: &str| -> Result<Page> {
        session::start()?;
        let mut page = Page::attach()?;
        page.open(&format!("{base}{route}"))?;
        Ok(page)
    };
    let route = flow.route.as_deref().unwrap_or("/");
    let mut page = open(route).map_err(|e| failed(0, route, &e))?;
    let variables = initial_variables();
    for (line, source, step) in &flow.steps {
        browser_step(&mut page, base, &variables, step).map_err(|e| failed(*line, source, &e))?;
    }
    let errors = page.errors().map_err(|e| failed(0, "page errors", &e))?;
    match errors.first() {
        None => Ok(()),
        Some(first) => Err(Failure { line: 0, step: "page errors".into(), reason: first.clone() }),
    }
}

#[derive(Default)]
struct HttpState {
    headers: BTreeMap<String, String>,
    variables: BTreeMap<String, String>,
    status: Option<u16>,
    body: String,
}

impl HttpState {
    fn expand(&self, text: &str) -> Result<String> {
        expand(&self.variables, text)
    }

    fn apply(&mut self, agent: &ureq::Agent, base: &str, step: &Step) -> Result<()> {
        match step {
            Step::Header { name, value } => {
                let value = self.expand(value)?;
                self.headers.insert(name.clone(), value);
            }
            Step::Request { method, path, body } => {
                let url = format!("{base}{}", self.expand(path)?);
                let body = body.as_deref().map(|b| self.expand(b)).transpose()?;
                self.send(agent, method, &url, body)?;
            }
            Step::Status(expected) => {
                let actual = self.status.context("no request was sent yet")?;
                if actual != *expected {
                    bail!("got status {actual}: {}", excerpt(&self.body));
                }
            }
            Step::Expect(text) => {
                if !self.body.contains(&self.expand(text)?) {
                    bail!("the response does not contain it: {}", excerpt(&self.body));
                }
            }
            Step::Absent(text) => {
                if self.body.contains(&self.expand(text)?) {
                    bail!("the response contains it: {}", excerpt(&self.body));
                }
            }
            Step::Save { variable, field } => {
                let json: serde_json::Value = serde_json::from_str(&self.body).context("the response is not JSON")?;
                let value = json.get(field).with_context(|| format!("the response has no `{field}` field"))?;
                let value = value.as_str().map_or_else(|| value.to_string(), str::to_string);
                self.variables.insert(variable.clone(), value);
            }
            _ => bail!("not an HTTP step"),
        }
        Ok(())
    }

    fn send(&mut self, agent: &ureq::Agent, method: &str, url: &str, body: Option<String>) -> Result<()> {
        let mut request = ureq::http::Request::builder().method(method).uri(url);
        for (name, value) in &self.headers {
            request = request.header(name, value);
        }
        let response = match body {
            Some(body) => agent.run(request.header("Content-Type", "application/json").body(body)?),
            None => agent.run(request.body(())?),
        };
        let mut response = response.with_context(|| format!("could not reach {url} (is the app running?)"))?;
        self.status = Some(response.status().as_u16());
        self.body = response.body_mut().read_to_string()?;
        Ok(())
    }
}

fn excerpt(body: &str) -> String {
    let flat = body.split_whitespace().collect::<Vec<_>>().join(" ");
    let short: String = flat.chars().take(200).collect();
    if short.is_empty() {
        "(empty body)".to_string()
    } else {
        short
    }
}

fn run_http(flow: &Flow, base: &str) -> Result<(), Failure> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .max_redirects(0)
        .allow_non_standard_methods(false)
        .timeout_global(Some(TIMEOUT))
        .build()
        .into();
    let mut state = HttpState { variables: initial_variables(), ..HttpState::default() };
    for (line, source, step) in &flow.steps {
        state.apply(&agent, base, step).map_err(|e| failed(*line, source, &e))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;

    /// Answers each connection with the next canned response.
    fn server(responses: Vec<&'static str>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for response in responses {
                let (mut stream, _) = listener.accept().unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut line = String::new();
                while reader.read_line(&mut line).unwrap() > 0 && !line.ends_with("\r\n\r\n") {}
                stream.write_all(response.as_bytes()).unwrap();
            }
        });
        base
    }

    fn flow(steps: &str) -> Flow {
        Flow::parse("f", &format!("user: u\ncode: c\n{steps}")).unwrap()
    }

    const OK: &str = "HTTP/1.1 200 OK\r\nContent-Length: 9\r\nConnection: close\r\n\r\n{\"id\":42}";
    const MISSING: &str = "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";

    #[test]
    fn a_saved_field_is_used_by_the_next_request() {
        let base = server(vec![OK, OK]);
        let steps = "GET /a\nexpect-status 200\nsave id id\nGET /a/${id}\nexpect 42";
        assert!(run_flow(&flow(steps), &base).is_ok());
    }

    #[test]
    fn an_error_status_is_a_result_to_assert_not_a_transport_failure() {
        let base = server(vec![MISSING]);
        assert!(run_flow(&flow("GET /nope\nexpect-status 404"), &base).is_ok());
    }

    #[test]
    fn a_wrong_status_names_the_step_that_failed() {
        let base = server(vec![MISSING]);
        let failure = run_flow(&flow("GET /nope\nexpect-status 200"), &base).unwrap_err();
        assert_eq!((failure.line, failure.step.as_str()), (4, "expect-status 200"));
        assert!(failure.reason.contains("404"), "{}", failure.reason);
    }

    #[test]
    fn unknown_variables_and_missing_fields_are_explained() {
        let unset = run_flow(&flow("GET /${PES_TEST_UNSET}\nexpect-status 200"), "http://127.0.0.1:9").unwrap_err();
        assert!(unset.reason.contains("is not set"), "{}", unset.reason);
        let base = server(vec![OK]);
        let missing = run_flow(&flow("GET /a\nsave x name\nexpect-status 200"), &base).unwrap_err();
        assert!(missing.reason.contains("no `name` field"), "{}", missing.reason);
    }

    #[test]
    fn expands_variables_and_rejects_an_unclosed_one() {
        let variables = initial_variables();
        let unique = &variables["unique"];
        assert_eq!(expand(&variables, "a-${unique}-${unique}").unwrap(), format!("a-{unique}-{unique}"));
        assert_eq!(expand(&variables, "no variables $ {here}").unwrap(), "no variables $ {here}");
        assert!(expand(&variables, "${open").is_err());
    }

    #[test]
    fn an_app_that_is_not_running_is_reported() {
        let failure = run_flow(&flow("GET /a\nexpect-status 200"), "http://127.0.0.1:9").unwrap_err();
        assert!(failure.reason.contains("is the app running?"), "{}", failure.reason);
    }
}
