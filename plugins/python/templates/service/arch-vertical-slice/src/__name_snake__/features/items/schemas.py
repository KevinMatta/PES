"""Request and response models of the items slice (validated by pydantic at the boundary)."""

from pydantic import BaseModel, ConfigDict, Field


class CreateItem(BaseModel):
    model_config = ConfigDict(extra="forbid")

    name: str = Field(min_length=1, max_length=100)
    quantity: int = Field(ge=0, le=1_000_000)


class Item(BaseModel):
    model_config = ConfigDict(frozen=True)

    id: str
    name: str
    quantity: int
