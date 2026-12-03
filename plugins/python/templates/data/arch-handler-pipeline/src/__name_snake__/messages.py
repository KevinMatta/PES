"""The unit of work the worker receives."""

from collections.abc import Mapping
from dataclasses import dataclass


@dataclass(frozen=True, slots=True)
class Message:
    """`id` must be unique per logical message: it is the idempotency key."""

    id: str
    type: str
    payload: Mapping[str, str]
