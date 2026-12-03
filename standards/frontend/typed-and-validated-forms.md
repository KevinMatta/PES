+++
id = "PES-FE-004"
name = "Typed and validated forms"
category = "frontend"
level = "recommended"
layer = "static"
summary = "Use strongly typed reactive forms with explicit validators."
applies_to = ["frontend"]
version = "1.0.0"
tools = ["Angular typed reactive forms", "strictTemplates"]
+++
## Rationale
Typed forms catch wrong field names and value types at compile time. Client validation improves feedback but never replaces server validation (SEC-002).

## Correct
```ts
form = new FormGroup({
  email: new FormControl('', { nonNullable: true, validators: [Validators.required, Validators.email] }),
});
```

## Incorrect
```ts
form: any = this.fb.group({ email: [''] });
```

## Enforcement
TypeScript `strict`, Angular `strictTemplates`, and `@typescript-eslint/no-explicit-any`.
