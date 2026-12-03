"""Liveness endpoint. This router is the only one mounted without authentication."""

from fastapi import APIRouter
from pydantic import BaseModel

router = APIRouter(tags=["operations"])


class HealthStatus(BaseModel):
    status: str


@router.get("/health", summary="Liveness probe")
async def health() -> HealthStatus:
    return HealthStatus(status="ok")
