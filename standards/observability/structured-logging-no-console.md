+++
id = "PES-OBS-001"
name = "Structured logging; no console output"
category = "observability"
level = "mandatory"
layer = "static"
summary = "Log through the logging framework with message templates and properties; never write to the console directly."
applies_to = ["*"]
version = "1.0.0"
tools = ["forbid_pattern", "Microsoft.Extensions.Logging", "ESLint no-console", "Roslyn CA2254"]
references = ["https://learn.microsoft.com/dotnet/core/extensions/logging"]
exceptions = "CLI tools whose purpose is writing to stdout may use it in their output layer, declared in exceptions.toml."
+++
## Rationale
Structured logs are queryable by property and carry levels, correlation ids and sinks. `Console.WriteLine` and `console.log` produce unfilterable noise, often leak data, and reach production by accident.

## Correct
```csharp
logger.LogInformation("Order {OrderId} created for {CustomerId}", order.Id, order.CustomerId);
```
```ts
private readonly log = inject(LoggerService);   // thin wrapper over the chosen sink
this.log.info('order created', { orderId });
```

## Incorrect
```csharp
Console.WriteLine($"Order {order.Id} created");
```
```ts
console.log('order created', order);
```

## Enforcement
`forbid_pattern` for `Console.Write` and `console.log` under `src` (tests excluded); ESLint `no-console` set to `error`. Roslyn CA2254 (message template should be a static expression) discourages interpolated log messages.
