+++
id = "PES-SEC-012"
name = "No dynamic code evaluation"
category = "security"
level = "mandatory"
layer = "static"
summary = "Never execute strings as code: no eval or exec, new Function, or string arguments to setTimeout/setInterval."
applies_to = ["frontend", "node-ts", "python"]
version = "1.0.0"
tools = ["ESLint no-eval", "ESLint no-implied-eval", "ESLint no-new-func"]
references = ["https://cheatsheetseries.owasp.org/cheatsheets/Cross_Site_Scripting_Prevention_Cheat_Sheet.html"]
exceptions = "none"
+++
## Rationale
Evaluating strings turns any injection of data into code execution and defeats Content Security Policy. A data-driven design (lookup tables, JSON parsing) always replaces it.

## Correct
```ts
const handlers: Record<string, () => void> = { save, cancel };
handlers[action]?.();
const data = JSON.parse(text);
```

## Incorrect
```ts
eval(expression);
const fn = new Function("a", "return " + body);
setTimeout("refresh()", 100);
```

## Enforcement
ESLint core rules `no-eval`, `no-implied-eval` and `no-new-func` set to `error`, plus `forbid_pattern` for `eval(` and `new Function(` in the frontend plugin.
