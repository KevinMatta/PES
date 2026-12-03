+++
id = "PES-FE-005"
name = "Centralized HTTP error handling"
category = "frontend"
level = "recommended"
layer = "design"
summary = "Handle HTTP errors once in an interceptor and map problem details to user-facing messages."
applies_to = ["frontend"]
version = "1.0.0"
tools = ["HttpInterceptorFn", "provideHttpClient"]
+++
## Rationale
Scattering `catchError` in every call duplicates logic and produces inconsistent messages. One interceptor handles 401 (re-login), 5xx (generic message) and parses RFC 9457 bodies (API-002).

## Correct
```ts
export const errorInterceptor: HttpInterceptorFn = (req, next) =>
  next(req).pipe(catchError(err => { inject(Notifier).show(toMessage(err)); return throwError(() => err); }));
provideHttpClient(withInterceptors([errorInterceptor]));
```

## Incorrect
Each component calling `.subscribe({ error: e => alert(e.message) })`.

## Enforcement
Review; `file_contains` for `withInterceptors` in the app config where the plugin checks it.
