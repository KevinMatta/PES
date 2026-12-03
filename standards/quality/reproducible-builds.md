+++
id = "PES-QUAL-005"
name = "Reproducible builds"
category = "quality"
level = "mandatory"
layer = "static"
summary = "Pin toolchains and commit lockfiles so the same commit builds the same way."
applies_to = ["*"]
version = "1.0.0"
tools = ["global.json", "package-lock.json", "npm ci"]
references = ["https://learn.microsoft.com/en-us/dotnet/core/tools/global-json", "https://docs.npmjs.com/cli/commands/npm-ci"]
exceptions = "none"
+++
## Rationale
Builds that depend on whatever SDK or package version is current fail on one machine and pass on another. Pinning the SDK and committing lockfiles makes CI, agents and developers see the same result.

## Correct
```json
{ "sdk": { "version": "10.0.100", "rollForward": "latestFeature" } }
```
```
package-lock.json committed; CI runs `npm ci`
```

## Incorrect
```
No global.json; package-lock.json in .gitignore; CI runs `npm install`
```

## Enforcement
- .NET: `global.json` present; optionally `RestorePackagesWithLockFile` for NuGet lock files.
- TypeScript: lockfile committed and CI uses `npm ci`.
