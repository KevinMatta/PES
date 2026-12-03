"""Worker health: the loop records a heartbeat; an orchestrator probe asks whether it is recent."""

import time
from collections.abc import Callable


class Health:
    def __init__(self, clock: Callable[[], float] = time.monotonic) -> None:
        self._clock = clock
        self._last_beat = clock()

    def beat(self) -> None:
        self._last_beat = self._clock()

    def is_healthy(self, max_age: float) -> bool:
        """True when the loop beat within the last `max_age` seconds."""
        return self._clock() - self._last_beat <= max_age
