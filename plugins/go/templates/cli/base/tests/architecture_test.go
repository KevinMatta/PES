package tests

import "testing"

func TestInternalMustNotDependOnCmd(t *testing.T) {
	assertNoImport(t, "internal", "cmd")
}

func TestCommandsMustNotDependOnCli(t *testing.T) {
	assertNoImport(t, "internal/commands", "internal/cli")
}

func TestCommandsMustNotDependOnOutput(t *testing.T) {
	assertNoImport(t, "internal/commands", "internal/output")
}

func TestCliMustNotDependOnCommands(t *testing.T) {
	assertNoImport(t, "internal/cli", "internal/commands")
}

func TestOutputMustNotDependOnCommands(t *testing.T) {
	assertNoImport(t, "internal/output", "internal/commands")
}

func TestApperrMustNotDependOnApp(t *testing.T) {
	assertNoImport(t, "internal/apperr", "internal/app")
}
