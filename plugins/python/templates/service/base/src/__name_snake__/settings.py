"""Runtime configuration, read once at startup from the environment."""

import os
from collections.abc import Mapping
from dataclasses import dataclass
from typing import Self

ENV_API_TOKENS = "APP_API_TOKENS"
ENV_CORS_ORIGINS = "APP_CORS_ORIGINS"
ENV_LOG_LEVEL = "APP_LOG_LEVEL"


def _split(raw: str) -> list[str]:
    return [item.strip() for item in raw.split(",") if item.strip()]


@dataclass(frozen=True, slots=True)
class Settings:
    """Immutable settings. Secrets come from the environment, never from source code."""

    api_tokens: frozenset[str] = frozenset()
    cors_origins: tuple[str, ...] = ()
    log_level: str = "INFO"

    def __post_init__(self) -> None:
        if "*" in self.cors_origins:
            msg = "CORS origins must be listed explicitly; '*' is not allowed"
            raise ValueError(msg)

    @classmethod
    def from_env(cls, environ: Mapping[str, str] | None = None) -> Self:
        """Build settings from `APP_API_TOKENS`, `APP_CORS_ORIGINS` and `APP_LOG_LEVEL`."""
        env = os.environ if environ is None else environ
        return cls(
            api_tokens=frozenset(_split(env.get(ENV_API_TOKENS, ""))),
            cors_origins=tuple(_split(env.get(ENV_CORS_ORIGINS, ""))),
            log_level=env.get(ENV_LOG_LEVEL, "INFO").upper(),
        )
