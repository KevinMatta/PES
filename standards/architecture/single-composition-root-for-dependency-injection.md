+++
id = "PES-ARCH-005"
name = "Single composition root for dependency injection"
category = "architecture"
level = "recommended"
layer = "design"
summary = "Wire dependencies in one place at application startup."
applies_to = ["*"]
version = "1.0.0"
tools = ["code review"]
+++
## Rationale
When objects create or look up their own collaborators, wiring is scattered and hard to change or test. One composition root (startup file, or an Angular application config) makes the object graph visible. Modules may expose an extension method that the root calls.

## Correct
```csharp
// Program.cs
builder.Services.AddOrders().AddBilling();
```

## Incorrect
```csharp
public class ReportJob { void Run() { var repo = new SqlRepo(Environment.GetEnvironmentVariable("DB")); } }
```

## Enforcement
Review. `new` of infrastructure types outside the root, or `IServiceProvider` injected into business classes, are the signals.
