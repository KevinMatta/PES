+++
id = "PES-SOLID-003"
name = "Liskov Substitution"
category = "solid"
level = "recommended"
layer = "design"
summary = "Subtypes must honor the contract of their base type."
applies_to = ["*"]
version = "1.0.0"
tools = ["code review", "contract tests"]
+++
## Rationale
Code written against a base type or interface must work with every implementation without special cases. Subtypes that throw NotSupported, tighten preconditions or weaken guarantees break callers in ways the compiler cannot see. Prefer composition when "is-a" is only approximate.

## Correct
```csharp
public interface IReader { string Read(); }
public sealed class FileReader : IReader { public string Read() => File.ReadAllText(path); }
```

## Incorrect
```csharp
public class ReadOnlyStore : Store {
    public override void Save(Item i) => throw new NotSupportedException();
}
```

## Enforcement
Review, plus a shared contract test suite run against every implementation of an interface.
