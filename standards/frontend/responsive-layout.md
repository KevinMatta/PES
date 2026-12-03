+++
id = "PES-FE-007"
name = "Responsive layout"
category = "frontend"
level = "contextual"
layer = "design"
summary = "Layouts adapt to the viewport sizes the product actually targets."
applies_to = ["frontend"]
version = "1.0.0"
tools = []
+++
## Rationale
Applies when users reach the product from phones or varied screens; internal desktop-only tools may declare that and skip it. Use fluid layout (flex/grid, relative units, container or media queries) rather than fixed pixel widths.

## Correct
```css
.grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(16rem, 1fr)); gap: 1rem; }
```

## Incorrect
```css
.page { width: 1280px; }
```

## Enforcement
Review and screenshots at target sizes (AI-006).
