+++
id = "PES-SIMPLE-002"
name = "KISS"
category = "simplicity"
level = "recommended"
layer = "instructions"
summary = "Choose the simplest design that meets the stated requirements."
applies_to = ["*"]
version = "1.0.0"
tools = ["code review"]
+++
## Rationale
Every moving part is a future bug and a future explanation. Prefer plain functions, data and the standard library over frameworks and indirection until a concrete requirement demands more. Simple does not mean naive: it means no more machinery than the problem needs.

## Correct
```ts
const active = users.filter(u => u.active);
```

## Incorrect
```ts
const active = new UserFilterPipeline(new ActiveUserSpecification(), new DefaultFilterStrategy()).run(users);
```

## Enforcement
Review and agent instructions; the complexity limits in the CPLX category give an objective backstop.
