+++
id = "PES-TEST-009"
name = "End-to-end tests for critical user journeys"
category = "testing"
level = "contextual"
layer = "test"
summary = "Cover the few journeys that must never break with end-to-end tests."
applies_to = ["*"]
version = "1.0.0"
tools = ["Playwright"]
references = ["https://playwright.dev"]
+++
## Rationale
Unit tests do not prove that the pieces work together in a real browser or process. A small set of e2e tests on revenue or login-critical paths catches wiring failures. Keep them few, isolated and deterministic, since they are the slowest and flakiest tests.

## Correct
```ts
test("user can sign in and place an order", async ({ page }) => {
  await page.goto("/login");
  await page.getByLabel("Email").fill("demo@example.com");
  // ...
  await expect(page.getByText("Order confirmed")).toBeVisible();
});
```

## Incorrect
```
Every form validation message is tested end-to-end; the suite takes 40 minutes and flakes daily.
```

## Enforcement
Playwright (or equivalent) run in CI on the main branch or before release.
