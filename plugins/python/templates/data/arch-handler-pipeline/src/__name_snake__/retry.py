"""Retry policy for transient failures."""

import time
from collections.abc import Callable
from dataclasses import dataclass


@dataclass(frozen=True, slots=True)
class RetryPolicy:
    """Exponential backoff: `base_delay * 2**attempt` seconds between attempts.

    `sleep` is injectable so tests never wait for real time.
    """

    max_attempts: int = 3
    base_delay: float = 0.5
    sleep: Callable[[float], None] = time.sleep
