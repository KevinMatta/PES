+++
id = "PES-TEST-007"
name = "Deterministic tests: no sleeps, real clocks or network"
category = "testing"
level = "recommended"
layer = "static"
summary = "Tests must not depend on wall-clock time, sleeps or external networks."
applies_to = ["*"]
version = "1.0.0"
tools = ["PES forbid_pattern", "fake timers", "TimeProvider"]
+++
## Rationale
Time- and network-dependent tests fail randomly, erode trust, and slow the suite. Inject the clock and fake the network so results depend only on inputs.

## Correct
```csharp
var clock = new FakeTimeProvider(new DateTimeOffset(2026, 1, 1, 0, 0, 0, TimeSpan.Zero));
var sut = new Expiry(clock);
clock.Advance(TimeSpan.FromDays(31));
```
```ts
vi.useFakeTimers(); vi.advanceTimersByTime(1000);
```

## Incorrect
```csharp
Thread.Sleep(2000);                    // wait for the job
await Task.Delay(500);                 // hope it finished
```

## Enforcement
PES `forbid_pattern` for `Thread.Sleep` and `Task.Delay` in test directories, and for `setTimeout` in specs without fake timers.
