+++
id = "PES-GOV-002"
name = "Deviations recorded with reason in exceptions.toml"
category = "governance"
level = "mandatory"
layer = "static"
summary = "Any deviation from a standard is an entry in .pes/exceptions.toml with a reason, never a silent skip."
applies_to = ["*"]
version = "1.0.0"
tools = ["pes exceptions loader"]
exceptions = "none"
manual_review_reason = "The exceptions file is validated when pes loads it (an invalid file aborts every command), but whether a reason is genuine and a deviation justified is a judgment for review."
+++
## Rationale
Standards allow deviation but not invisibility. A recorded exception names the standard, the scope and the reason, so it can be reviewed and revisited. Unrecorded deviations become the norm.

## Correct
```toml
[[exception]]
standard = "PES-CLEAN-003"
path = "src/Generated/**"
reason = "Generated code; regenerated from the schema."
```

## Incorrect
Editing the lock file or disabling a check in CI to get a green build.

## Enforcement
`pes` refuses to run with an invalid `.pes/exceptions.toml`. Review checks that each reason is real and scoped narrowly. Never add an exception on your own to pass a check; ask the user.
