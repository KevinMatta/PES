package tests

import "testing"

func TestInternalMustNotDependOnCmd(t *testing.T) {
	assertNoImport(t, "internal", "cmd")
}

func TestQueueMustNotDependOnWorker(t *testing.T) {
	assertNoImport(t, "internal/queue", "internal/worker")
}

func TestQueueMustNotDependOnHandler(t *testing.T) {
	assertNoImport(t, "internal/queue", "internal/handler")
}

func TestWorkerMustNotDependOnHandler(t *testing.T) {
	assertNoImport(t, "internal/worker", "internal/handler")
}
