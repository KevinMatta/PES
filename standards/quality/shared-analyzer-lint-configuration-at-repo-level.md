+++
id = "PES-QUAL-004"
name = "Shared analyzer/lint configuration at repo level"
category = "quality"
level = "mandatory"
layer = "static"
summary = "Define analyzer and lint settings once at the repo root, not per project."
applies_to = ["*"]
version = "1.0.0"
tools = ["Directory.Build.props", "eslint.config.js"]
references = ["https://learn.microsoft.com/en-us/visualstudio/msbuild/customize-by-directory"]
exceptions = "A project may tighten (never loosen) shared rules via its own override."
+++
## Rationale
Per-project settings drift apart and new projects start unprotected. A shared root configuration makes the quality bar identical everywhere and gives one place to change it.

## Correct
```xml
<!-- Directory.Build.props at repo root -->
<Project>
  <PropertyGroup>
    <Nullable>enable</Nullable>
    <TreatWarningsAsErrors>true</TreatWarningsAsErrors>
    <EnforceCodeStyleInBuild>true</EnforceCodeStyleInBuild>
  </PropertyGroup>
</Project>
```
```js
// eslint.config.js at repo root, shared by all packages
export default [/* base rules */];
```

## Incorrect
```
Each .csproj repeats (or omits) its own <Nullable> and <TreatWarningsAsErrors>;
every Angular app has its own divergent .eslintrc.
```

## Enforcement
- .NET: `Directory.Build.props` (and `.editorconfig`) must exist at the repo root.
- TypeScript: root `eslint.config.js` must exist and be used by lint scripts.
