+++
id = "PES-FE-010"
name = "Routing: lazy loading and guards"
category = "frontend"
level = "recommended"
layer = "design"
summary = "Lazy-load feature routes and protect restricted routes with functional guards."
applies_to = ["frontend"]
version = "1.0.0"
tools = ["CanActivateFn", "loadComponent"]
+++
## Rationale
Routing is where bundle splitting and access control meet. Guards improve UX only; the server always enforces authorization (SEC-005). Lazy loading follows PERF-008.

## Correct
```ts
{ path: 'admin', canActivate: [adminGuard], loadChildren: () => import('./admin/routes').then(m => m.ADMIN_ROUTES) }
```

## Incorrect
Hiding admin links in the UI with no guard, and trusting that as security.

## Enforcement
Review; PERF-008 checks lazy loading.
