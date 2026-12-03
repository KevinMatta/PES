+++
id = "PES-FE-001"
name = "Small components; presentational vs container split"
category = "frontend"
level = "recommended"
layer = "design"
summary = "Keep components small; separate data-fetching containers from presentational components."
applies_to = ["frontend"]
version = "1.0.0"
tools = ["max_lines"]
+++
## Rationale
Presentational components receive inputs and emit outputs, so they are easy to test and reuse. Containers own data access and state. Mixed components grow unbounded and resist change. File size limits (CLEAN-003) back this up.

## Correct
```ts
@Component({ selector: 'app-order-card', changeDetection: ChangeDetectionStrategy.OnPush, template: `...` })
export class OrderCard { order = input.required<Order>(); selected = output<Order>(); }
```

## Incorrect
A component that injects `HttpClient`, transforms data, manages form state and renders 400 lines of template.

## Enforcement
File-size checks (CLEAN-003) and review; ARCH-002 forbids `HttpClient` in components where configured.
