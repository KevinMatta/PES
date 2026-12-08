## Go (standard library first)
- Setup: `go mod download`. Check: `go vet ./...`, `go tool staticcheck ./...`, `go tool revive -config revive.toml -set_exit_status ./...`, `go test ./...`.
- Layout: `cmd/<name>/main.go` is only the composition root; logic lives in `internal/`; tests live in `tests/`, including dependency rules in `architecture_test.go`.
- Return errors and wrap them with `fmt.Errorf("...: %w", err)`. Never discard an error with `_`. No `panic` outside `main`.
- Log with `log/slog` and structured fields. No `fmt.Print*` in `internal/`.
- Pass `context.Context` as the first argument of anything that blocks, and honour cancellation.
- Add a dependency only with a reason; keep `go.mod` and `go.sum` committed.
