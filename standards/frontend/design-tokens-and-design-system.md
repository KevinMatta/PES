+++
id = "PES-FE-008"
name = "Design tokens / design system"
category = "frontend"
level = "contextual"
layer = "design"
summary = "Centralize colors, spacing and typography as tokens once the UI grows beyond a few screens."
applies_to = ["frontend"]
version = "1.0.0"
tools = ["CSS custom properties"]
+++
## Rationale
Scattered literal values make restyling and theming painful and cause visual drift. Tokens give one place to change. Proportionality: a small app needs a single stylesheet of custom properties, not a full design system.

## Correct
```css
:root { --color-primary: #1f6feb; --space-2: 0.5rem; }
.button { background: var(--color-primary); padding: var(--space-2); }
```

## Incorrect
`#1f6feb` and `8px` repeated in dozens of component stylesheets.

## Enforcement
Review; optionally a stylelint rule banning raw colors outside the token file.
