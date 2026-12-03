+++
id = "PES-PERF-008"
name = "Lazy-loaded routes and features"
category = "performance"
level = "recommended"
layer = "static"
summary = "Load feature routes lazily so the initial bundle contains only what the first screen needs."
applies_to = ["frontend"]
version = "1.0.0"
tools = ["Angular loadComponent", "loadChildren"]
references = ["https://angular.dev/best-practices/runtime-performance"]
+++
## Rationale
Eager imports of every feature inflate the initial bundle and delay first render. Lazy loading splits code per route at almost no cost.

## Correct
```ts
{ path: 'orders', loadComponent: () => import('./orders/orders.page').then(m => m.OrdersPage) }
```

## Incorrect
```ts
import { OrdersPage } from './orders/orders.page';
{ path: 'orders', component: OrdersPage }
```

## Enforcement
Frontend `forbid_pattern` on `component:` in non-root routes configuration files, and budgets (PERF-006) catching growth.
