"""Failure classes that drive the retry policy."""


class TransientError(Exception):
    """A temporary failure (timeout, 503). The pipeline retries with backoff."""


class PermanentError(Exception):
    """A failure that retrying cannot fix (invalid payload). The message is dead-lettered."""
