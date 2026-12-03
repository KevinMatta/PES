"""RFC 9457 problem details for every error the service returns."""

import logging
from collections.abc import Mapping
from http import HTTPStatus
from typing import cast

from fastapi import FastAPI, Request
from fastapi.exceptions import RequestValidationError
from fastapi.responses import JSONResponse
from pydantic import BaseModel
from starlette.exceptions import HTTPException as StarletteHTTPException

logger = logging.getLogger(__name__)

PROBLEM_MEDIA_TYPE = "application/problem+json"


class ProblemDetails(BaseModel):
    """Body of every error response (RFC 9457)."""

    type: str = "about:blank"
    title: str
    status: int
    detail: str | None = None
    errors: list[dict[str, str]] | None = None


PROBLEM_RESPONSES: dict[int | str, dict[str, object]] = {
    401: {"model": ProblemDetails, "description": "Missing or invalid credentials"},
    422: {"model": ProblemDetails, "description": "Request validation failed"},
    500: {"model": ProblemDetails, "description": "Unexpected server error"},
}


def problem_response(
    problem: ProblemDetails, headers: Mapping[str, str] | None = None
) -> JSONResponse:
    """Serialize `problem` with the `application/problem+json` media type."""
    return JSONResponse(
        problem.model_dump(exclude_none=True),
        status_code=problem.status,
        media_type=PROBLEM_MEDIA_TYPE,
        headers=headers,
    )


async def http_exception_handler(_request: Request, exc: Exception) -> JSONResponse:
    http_exc = cast(StarletteHTTPException, exc)
    title = HTTPStatus(http_exc.status_code).phrase
    problem = ProblemDetails(title=title, status=http_exc.status_code, detail=http_exc.detail)
    return problem_response(problem, http_exc.headers)


async def validation_exception_handler(_request: Request, exc: Exception) -> JSONResponse:
    validation_exc = cast(RequestValidationError, exc)
    errors = [
        {"field": ".".join(str(part) for part in err["loc"]), "message": err["msg"]}
        for err in validation_exc.errors()
    ]
    problem = ProblemDetails(
        title="Request validation failed",
        status=HTTPStatus.UNPROCESSABLE_ENTITY,
        detail="One or more fields are invalid.",
        errors=errors,
    )
    return problem_response(problem)


async def unhandled_exception_handler(request: Request, exc: Exception) -> JSONResponse:
    """Log the real error with its request id; tell the client nothing about internals."""
    logger.error(
        "unhandled exception",
        exc_info=exc,
        extra={"request_id": getattr(request.state, "request_id", None)},
    )
    problem = ProblemDetails(title="Internal Server Error", status=HTTPStatus.INTERNAL_SERVER_ERROR)
    return problem_response(problem)


def register_error_handlers(app: FastAPI) -> None:
    app.add_exception_handler(StarletteHTTPException, http_exception_handler)
    app.add_exception_handler(RequestValidationError, validation_exception_handler)
    app.add_exception_handler(Exception, unhandled_exception_handler)
