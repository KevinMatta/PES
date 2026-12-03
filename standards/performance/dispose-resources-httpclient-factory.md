+++
id = "PES-PERF-002"
name = "Dispose resources; HttpClient via factory"
category = "performance"
level = "recommended"
layer = "static"
summary = "Dispose IDisposable resources deterministically and obtain HttpClient from IHttpClientFactory."
applies_to = ["dotnet"]
version = "1.0.0"
tools = ["Roslyn CA2000", "Roslyn CA2213", "IHttpClientFactory"]
references = ["https://learn.microsoft.com/dotnet/core/extensions/httpclient-factory"]
+++
## Rationale
Undisposed streams, connections and handlers leak handles. `new HttpClient()` per request exhausts sockets, while a static one ignores DNS changes. The factory manages handler lifetime.

## Correct
```csharp
builder.Services.AddHttpClient<PaymentsClient>(c => c.BaseAddress = new("https://pay.example.com"));
await using var stream = File.OpenRead(path);
```

## Incorrect
```csharp
var client = new HttpClient();     // created per call, never disposed correctly
var stream = File.OpenRead(path);  // no using
```

## Enforcement
Roslyn CA2000 (dispose objects before losing scope), CA2213 (disposable fields should be disposed) and `forbid_pattern` for `new HttpClient(` outside composition code.
