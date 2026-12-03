"""The only module that writes to the terminal (ruff T201 is allowed here and nowhere else)."""

import sys


def emit(text: str) -> None:
    """Write a result line to stdout."""
    print(text, file=sys.stdout)


def emit_error(text: str) -> None:
    """Write a diagnostic line to stderr."""
    print(text, file=sys.stderr)
