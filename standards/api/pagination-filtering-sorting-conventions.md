+++
id = "PES-API-006"
name = "Pagination, filtering, sorting conventions"
category = "api"
level = "recommended"
layer = "design"
summary = "Use one documented convention for paging, filtering and sorting across all collection endpoints."
applies_to = ["api"]
version = "1.0.0"
tools = []
+++
## Rationale
Clients learn one shape once. Pick page/pageSize or cursor-based paging, return total or next-cursor consistently, whitelist sortable fields (never pass user input into an `ORDER BY`), and cap page size (PERF-004).

## Correct
```
GET /orders?page=2&pageSize=25&sort=-createdAt&status=open
{ "items": [...], "page": 2, "pageSize": 25, "total": 140 }
```

## Incorrect
Each endpoint inventing its own parameter names and response envelope.

## Enforcement
Review and contract tests.
