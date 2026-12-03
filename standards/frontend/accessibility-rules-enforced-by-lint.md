+++
id = "PES-FE-003"
name = "Accessibility rules enforced by lint"
category = "frontend"
level = "mandatory"
layer = "static"
summary = "Enable the template accessibility lint rules and fix every violation."
applies_to = ["frontend"]
version = "1.0.0"
tools = ["angular-eslint template accessibility rules"]
references = ["https://angular.dev/best-practices/a11y"]
exceptions = "none"
+++
## Rationale
Accessibility is a requirement, and most defects (missing alt text, unlabeled controls, click handlers on divs) are detectable statically. Automated lint does not replace testing with a screen reader, but it removes the cheap failures permanently.

## Correct
```html
<img src="logo.svg" alt="Company logo" />
<button type="button" (click)="save()">Save</button>
```

## Incorrect
```html
<img src="logo.svg" />
<div (click)="save()">Save</div>
```

## Enforcement
`eslint.config.js` enables the `@angular-eslint/template` accessibility rules, for example `accessibility-alt-text`, `accessibility-elements-content`, `accessibility-label-for`, `click-events-have-key-events`, `interactive-supports-focus` and `valid-aria`, as errors, checked by `file_contains` and run by `ng lint`.
