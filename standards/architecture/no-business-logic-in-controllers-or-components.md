+++
id = "PES-ARCH-002"
name = "No business logic in controllers/components"
category = "architecture"
level = "mandatory"
layer = "static"
summary = "Controllers and UI components delegate; rules and data access live elsewhere."
applies_to = ["*"]
version = "1.0.0"
tools = ["PES forbid_pattern", "ESLint no-restricted-imports"]
exceptions = "Trivial pass-through endpoints in a minimal-api profile may call a handler directly; they must still hold no rules or data access."
+++
## Rationale
Controllers and components are entry points bound to a transport or view. Business rules placed there cannot be reused, are hard to test without the framework, and get duplicated. Keep them to translating input, calling a use case, and shaping output.

## Correct
```csharp
[HttpPost] public async Task<IActionResult> Create(CreateOrder cmd, CancellationToken ct)
    => Ok(await _orders.CreateAsync(cmd, ct));
```
```ts
save() { this.orders.create(this.form.getRawValue()).subscribe(); }
```

## Incorrect
```csharp
public async Task<IActionResult> Create(CreateOrder cmd) {
    var total = cmd.Lines.Sum(l => l.Price * l.Qty) * (cmd.IsVip ? 0.9m : 1m);
    _db.Orders.Add(new Order { Total = total });  // DbContext and pricing in the controller
```
```ts
constructor(private http: HttpClient) {}   // component calls HTTP directly
```

## Enforcement
- .NET: PES `forbid_pattern` for `DbContext` use inside controller files.
- Angular: PES `forbid_pattern` for `HttpClient` injection in `*.component.ts`; ESLint `no-restricted-imports` as an alternative.
