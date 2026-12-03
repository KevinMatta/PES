+++
id = "PES-TEST-008"
name = "Mutation testing for critical logic"
category = "testing"
level = "contextual"
layer = "test"
summary = "Run mutation testing on critical logic to prove the tests can fail."
applies_to = ["*"]
version = "1.0.0"
tools = ["Stryker.NET", "StrykerJS"]
references = ["https://stryker-mutator.io"]
+++
## Rationale
Coverage says code ran, not that a wrong result would be caught. Mutation testing changes the code and checks that tests fail. It is slow, so apply it to critical or financial logic, not the whole repo.

## Correct
```
dotnet stryker --project Pricing.csproj   # scheduled, threshold on the pricing module
```

## Incorrect
```
Pricing has 95% coverage but removing the discount line breaks no test.
```

## Enforcement
Stryker.NET or StrykerJS in a scheduled or pre-release job, limited to named modules.
