+++
id = "PES-DEP-001"
name = "New dependencies justified and versions pinned"
category = "dependencies"
level = "recommended"
layer = "instructions"
summary = "Add a dependency only when it earns its weight, record why, and pin its version."
applies_to = ["*"]
version = "1.0.0"
tools = ["Central Package Management", "package-lock.json", "packages.lock.json"]
+++
## Rationale
Every dependency adds attack surface, upgrade work and licensing risk. Before adding one, check that the standard library or an existing dependency cannot do the job, that it is maintained, and that its license is acceptable. Pinned versions plus a committed lockfile make builds reproducible (QUAL-005).

## Correct
```xml
<!-- Directory.Packages.props -->
<ManagePackageVersionsCentrally>true</ManagePackageVersionsCentrally>
<PackageVersion Include="Serilog.AspNetCore" Version="9.0.0" />
```
The pull request or commit message says why the package was added.

## Incorrect
`Version="*"` ranges, or adding a large utility library for a single helper function.

## Enforcement
Instructions and review. Lockfile presence is checked by QUAL-005.
