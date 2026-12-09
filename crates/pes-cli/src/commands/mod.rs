mod adopt;
mod architecture;
mod audit;
pub mod create;
mod docs;
mod doctor;
mod eval;
pub mod fixtures;
mod flow;
mod gate;
mod info;
mod insight;
mod mcp;
mod ratchet;
mod skills;
mod standards;
mod sync;
mod ui;
mod update;
mod validate;
mod workspace;

use crate::app::App;
use crate::cli::{Cli, Command};
use anyhow::Result;

/// Dispatch a parsed command. Returns the process exit code.
pub fn dispatch(cli: Cli) -> Result<i32> {
    let app = App::load()?;
    match cli.command {
        Command::Create(a) => create::run(&app, a),
        Command::Validate(a) => validate::run(&app, a),
        Command::Audit(a) => audit::run_audit(&app, a),
        Command::Update(a) => update::run(&app, a),
        Command::Adopt(a) => adopt::run_adopt(&app, a),
        Command::Gate(a) => gate::run_gate(&app, a),
        Command::Ratchet(a) => ratchet::run_ratchet(&app, a),
        Command::Mcp(a) => mcp::run_mcp(a),
        Command::Workspace(a) => workspace::run_workspace(&app, a),
        Command::Prompt(a) => architecture::prompt(&app, a),
        Command::Arch(a) => architecture::arch(&app, a),
        Command::Doctor(a) => doctor::run(&app, a),
        Command::Standards(a) => standards::run(&app, a),
        Command::Info(a) => info::run(&app, a),
        Command::Sync(a) => sync::run(&app, a),
        Command::Skills(a) => skills::run(&app, a),
        Command::Context(a) => insight::context(&app, a),
        Command::Map(a) => insight::map(&app, a),
        Command::Metrics(a) => insight::metrics(&app, a),
        Command::Learn(a) => docs::learn(&app, a),
        Command::Eval(a) => eval::run_eval(&app, a),
        Command::Spec(a) => docs::spec(&app, a),
        Command::Adr(a) => docs::adr(&app, a),
        Command::Ui(a) => ui::run_ui(a),
        Command::Flow(a) => flow::run(a),
    }
}
