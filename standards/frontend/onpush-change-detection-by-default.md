+++
id = "PES-FE-009"
name = "OnPush change detection (or signals) by default"
category = "frontend"
level = "mandatory"
layer = "static"
summary = "Angular components use ChangeDetectionStrategy.OnPush."
applies_to = ["frontend"]
version = "1.0.0"
tools = ["@angular-eslint/prefer-on-push-component-change-detection"]
references = ["https://angular.dev/best-practices/runtime-performance"]
exceptions = "none"
+++
## Rationale
Default change detection checks every component on every event. OnPush limits checks to changed inputs, events and signals, making performance predictable and pushing code toward immutable data and signals.

## Correct
```ts
@Component({
  selector: 'app-order-list',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `...`,
})
export class OrderList {}
```

## Incorrect
```ts
@Component({ selector: 'app-order-list', template: `...` })   // Default strategy
export class OrderList {}
```

## Enforcement
ESLint rule `@angular-eslint/prefer-on-push-component-change-detection` set to `error`, verified by `file_contains` in `eslint.config.js` and run by `ng lint`.
