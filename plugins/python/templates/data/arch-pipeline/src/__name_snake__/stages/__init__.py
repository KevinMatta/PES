"""Pipeline stages. A stage is a function from one stream of records to another.

Stages import only `models`, never each other or the runner, so each is testable alone.
"""

from collections.abc import Callable, Iterable, Iterator

type Stage[TIn, TOut] = Callable[[Iterable[TIn]], Iterator[TOut]]
