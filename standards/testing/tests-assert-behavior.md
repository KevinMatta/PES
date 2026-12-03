+++
id = "PES-TEST-002"
name = "Tests assert behavior (no empty or tautological tests)"
category = "testing"
level = "mandatory"
layer = "static"
summary = "Every test must make a meaningful assertion about observable behavior."
applies_to = ["*"]
version = "1.0.0"
tools = ["PES forbid_pattern", "eslint-plugin-jest jest/expect-expect"]
exceptions = "none"
+++
## Rationale
A test that cannot fail gives false confidence, which is worse than no test. Empty bodies and `expect(true)` are typical when tests are generated only to satisfy a gate.

## Correct
```ts
it("applies a 10% VIP discount", () => {
  expect(price(order, { vip: true })).toBe(90);
});
```
```csharp
[Fact] public void Vip_gets_discount() => Assert.Equal(90m, Price(order, vip: true));
```

## Incorrect
```ts
it("works", () => { expect(true).toBe(true); });
it("later", () => {});
```
```csharp
[Fact] public void Works() => Assert.True(true);
```

## Enforcement
- All: PES `forbid_pattern` for `expect(true)`, `Assert.True(true)` and empty `it(...)` bodies.
- Jest projects may add `jest/expect-expect` from eslint-plugin-jest.
