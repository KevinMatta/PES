+++
id = "PES-TEST-004"
name = "Every bug fix ships a regression test"
category = "testing"
level = "mandatory"
layer = "instructions"
summary = "A bug fix includes a test that fails before the fix and passes after."
applies_to = ["*"]
version = "1.0.0"
tools = ["diff review"]
exceptions = "Defects in configuration, docs or infrastructure that cannot be exercised by an automated test; state this in the change description."
manual_review_reason = "Whether a diff contains a test that reproduces the reported bug cannot be decided by a static check; reviewers verify it in the diff review protocol."
+++
## Rationale
A bug that was fixed once and is not covered will come back. Writing the failing test first proves the bug is understood and that the fix is what makes it pass.

## Correct
```csharp
[Fact] public void Total_is_zero_for_empty_order()   // reproduces issue #482
    => Assert.Equal(0m, new Order().Total());
```

## Incorrect
```
Fix commit changes Order.Total() only; no test added or changed.
```

## Enforcement
No executable check. The review protocol requires that a bug-fix diff contains a new or changed test that fails on the previous code; agents should run it against the unfixed code to prove it.
