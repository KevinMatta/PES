"""The Item entity and its domain errors."""

from dataclasses import dataclass


class ItemNotFoundError(LookupError):
    """Raised when an item id does not exist."""


@dataclass(frozen=True, slots=True)
class Item:
    id: str
    name: str
    quantity: int
