+++
id = "PES-DEP-002"
name = "License compliance"
category = "dependencies"
level = "contextual"
layer = "static"
summary = "Check dependency licenses against the project's policy when it is distributed or commercial."
applies_to = ["*"]
version = "1.0.0"
tools = ["license scanner of the ecosystem"]
+++
## Rationale
Copyleft or restrictive licenses can create legal obligations for distributed or commercial software. Applies when the project is shipped to others or has a stated license policy; internal tools may skip it.

## Correct
Keep a short allow-list (for example MIT, Apache-2.0, BSD) in the repository and fail the build on any dependency outside it, with explicit approved exceptions.

## Incorrect
Pulling in a package with an unknown or incompatible license because the build passed.

## Enforcement
A license scanner for each ecosystem run in CI (checked when the project defines a license policy). Exceptions go through GOV-002.
