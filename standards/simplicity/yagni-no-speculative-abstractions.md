+++
id = "PES-SIMPLE-003"
name = "YAGNI: no speculative abstractions"
category = "simplicity"
level = "recommended"
layer = "instructions"
summary = "Do not build for requirements nobody has stated."
applies_to = ["*"]
version = "1.0.0"
tools = ["code review"]
+++
## Rationale
Guesses about future needs are usually wrong, and the abstraction built for them must still be maintained and understood. Add a seam when a second real use case arrives; refactoring to it later is cheap when tests exist.

## Correct
```csharp
public sealed class EmailSender { public Task SendAsync(Message m) => ...; }  // one implementation today
```

## Incorrect
```csharp
public interface IMessageSenderFactory<TMessage, TChannel> { ... }  // only email exists, and no plan for others
```

## Enforcement
Review and agent instructions. Interfaces with one implementation and no test seam purpose are a review prompt, not an automatic failure.
