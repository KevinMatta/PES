// Package apperr defines the typed errors of the tool and their process exit codes.
package apperr

import "errors"

// Kind classifies an error for exit-code mapping.
type Kind int

// Error kinds.
const (
	KindUsage   Kind = iota + 1 // wrong flags or arguments
	KindInvalid                 // well-formed command, invalid input values
	KindFailure                 // computation or I/O failure
)

// Exit codes (sysexits.h style).
const (
	ExitOK      = 0
	ExitUsage   = 2
	ExitInvalid = 65
	ExitFailure = 70
)

// Error is a classified error with an optional cause.
type Error struct {
	Kind Kind
	Msg  string
	Err  error
}

// New creates a classified error.
func New(kind Kind, msg string) *Error {
	return &Error{Kind: kind, Msg: msg}
}

// Wrap creates a classified error that wraps a cause.
func Wrap(kind Kind, msg string, err error) *Error {
	return &Error{Kind: kind, Msg: msg, Err: err}
}

func (e *Error) Error() string {
	if e.Err == nil {
		return e.Msg
	}
	return e.Msg + ": " + e.Err.Error()
}

// Unwrap returns the cause.
func (e *Error) Unwrap() error { return e.Err }

// ExitCode maps an error to a process exit code; nil is success.
func ExitCode(err error) int {
	if err == nil {
		return ExitOK
	}
	var typed *Error
	if !errors.As(err, &typed) {
		return ExitFailure
	}
	switch typed.Kind {
	case KindUsage:
		return ExitUsage
	case KindInvalid:
		return ExitInvalid
	default:
		return ExitFailure
	}
}
