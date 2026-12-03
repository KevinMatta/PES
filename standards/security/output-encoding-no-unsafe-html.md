+++
id = "PES-SEC-003"
name = "Output encoding; no unsafe HTML injection"
category = "security"
level = "mandatory"
layer = "static"
summary = "Render untrusted data through the framework's encoding; never inject raw HTML or bypass sanitization."
applies_to = ["frontend"]
version = "1.0.0"
tools = ["forbid_pattern", "Angular DomSanitizer"]
references = ["https://angular.dev/best-practices/security", "https://cheatsheetseries.owasp.org/cheatsheets/Cross_Site_Scripting_Prevention_Cheat_Sheet.html"]
exceptions = "none"
+++
## Rationale
Angular escapes interpolated values and sanitizes `[innerHTML]` by default. XSS appears when code opts out of that protection. Treat any opt-out as a vulnerability to eliminate, not a tool to use.

## Correct
```html
<p>{{ comment.text }}</p>
```
If rich text is required, render it from a trusted, server-sanitized source and keep Angular's built-in sanitization on.

## Incorrect
```ts
this.html = this.sanitizer.bypassSecurityTrustHtml(userInput);
this.el.nativeElement.innerHTML = userInput;
document.write(userInput);
```

## Enforcement
Frontend plugins use `forbid_pattern` for `bypassSecurityTrust`, assignments to `.innerHTML` / `.outerHTML`, and `document.write`. Other frameworks: ban their equivalent (for example React `dangerouslySetInnerHTML`).
