package tests

import "testing"

func TestInternalMustNotDependOnCmd(t *testing.T) {
	assertNoImport(t, "internal", "cmd")
}

func TestDomainMustNotDependOnTransport(t *testing.T) {
	assertNoImport(t, "internal/domain", "internal/transport")
}

func TestDomainMustNotDependOnStore(t *testing.T) {
	assertNoImport(t, "internal/domain", "internal/store")
}

func TestDomainMustNotDependOnConfig(t *testing.T) {
	assertNoImport(t, "internal/domain", "internal/config")
}

func TestStoreMustNotDependOnTransport(t *testing.T) {
	assertNoImport(t, "internal/store", "internal/transport")
}

func TestTransportMustNotDependOnStore(t *testing.T) {
	assertNoImport(t, "internal/transport", "internal/store")
}

func TestValidationMustNotDependOnTransport(t *testing.T) {
	assertNoImport(t, "internal/validation", "internal/transport")
}
