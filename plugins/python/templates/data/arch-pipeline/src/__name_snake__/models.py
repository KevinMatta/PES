"""Typed, immutable records that flow between pipeline stages."""

from collections.abc import Mapping
from dataclasses import dataclass

type RawRow = Mapping[str, str]


@dataclass(frozen=True, slots=True)
class Sale:
    sku: str
    quantity: int
    unit_price_cents: int


@dataclass(frozen=True, slots=True)
class Reject:
    """A row that failed validation, kept for the data-quality report instead of being dropped."""

    line: int
    reason: str


@dataclass(frozen=True, slots=True)
class SkuTotal:
    sku: str
    quantity: int
    revenue_cents: int
