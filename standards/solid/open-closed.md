+++
id = "PES-SOLID-002"
name = "Open/Closed"
category = "solid"
level = "recommended"
layer = "design"
summary = "Extend behavior by adding code at known variation points, not by editing stable code."
applies_to = ["*"]
version = "1.0.0"
tools = ["code review"]
+++
## Rationale
When a type of change recurs (new payment method, new export format), a seam at that variation point lets you add a case without touching tested code. Introduce the seam only after the variation is real (see SIMPLE-003): speculative extension points are cost without benefit.

## Correct
```ts
interface Exporter { format: string; export(data: Report): string }
const exporters = new Map(list.map(e => [e.format, e]));   // add a new exporter, no edits here
```

## Incorrect
```ts
function exportReport(r: Report, f: string) {
  if (f === "csv") {...} else if (f === "json") {...} else if (f === "xml") {...} // edited for every format
}
```

## Enforcement
Design review; CPLX-006 flags the usual symptom (large switches that grow with each variant).
