"""Errors that commands raise for expected failures; the CLI turns them into exit code 1."""


class CommandError(Exception):
    """A user-facing failure. The message is printed to stderr as is."""
