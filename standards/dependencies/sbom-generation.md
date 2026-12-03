+++
id = "PES-DEP-003"
name = "SBOM generation"
category = "dependencies"
level = "contextual"
layer = "static"
summary = "Generate a software bill of materials for each release when customers or regulation require it."
applies_to = ["*"]
version = "1.0.0"
tools = ["CycloneDX", "SPDX"]
+++
## Rationale
An SBOM lists every component in a build, so you can answer "are we affected?" within minutes when a vulnerability is announced. Applies to distributed products and regulated contexts; skip for internal throwaway tools.

## Correct
Produce a CycloneDX or SPDX document in the release pipeline and attach it to the release artifact.

## Incorrect
Reconstructing the dependency list by hand after an incident.

## Enforcement
A CI step generating the SBOM with an ecosystem tool; presence of the step is checked when the project opts in.
