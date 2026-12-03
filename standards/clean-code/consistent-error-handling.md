+++
id = "PES-CLEAN-005"
name = "Consistent error handling (no swallowed exceptions)"
category = "clean-code"
level = "mandatory"
layer = "static"
summary = "Never swallow errors: handle, translate or rethrow them."
applies_to = ["*"]
version = "1.0.0"
tools = ["ESLint no-empty", "ESLint no-useless-catch", "PES forbid_pattern"]
references = ["https://eslint.org/docs/latest/rules/no-empty"]
exceptions = "A catch that intentionally ignores a specific, named exception type is allowed with a comment explaining why ignoring is safe."
+++
## Rationale
An empty catch turns a failure into silent wrong behavior that surfaces much later and far from the cause. Errors must be handled meaningfully, wrapped with context, or propagated.

## Correct
```csharp
try { await store.SaveAsync(order, ct); }
catch (DbUpdateConcurrencyException ex)
{
    throw new OrderConflictException(order.Id, ex);
}
```

## Incorrect
```csharp
try { await store.SaveAsync(order, ct); }
catch { }
```
```ts
try { await save(order); } catch (e) { }
```

## Enforcement
- .NET: PES `forbid_pattern` for empty `catch { }` blocks; CA1031 can flag overly general catches.
- TypeScript: ESLint `no-empty` (empty catch blocks are reported unless `allowEmptyCatch` is set) and `no-useless-catch`.
