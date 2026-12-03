from fastapi.testclient import TestClient


def test_health_is_public_and_reports_ok(anonymous_client: TestClient) -> None:
    response = anonymous_client.get("/health")

    assert response.status_code == 200
    assert response.json() == {"status": "ok"}


def test_openapi_document_is_published_and_describes_the_api(
    anonymous_client: TestClient,
) -> None:
    response = anonymous_client.get("/openapi.json")

    assert response.status_code == 200
    paths = response.json()["paths"]
    assert {"/health", "/items", "/items/{item_id}"} <= set(paths)


def test_responses_carry_security_headers_and_request_id(anonymous_client: TestClient) -> None:
    response = anonymous_client.get("/health", headers={"X-Request-ID": "abc-123"})

    assert response.headers["X-Request-ID"] == "abc-123"
    assert response.headers["X-Content-Type-Options"] == "nosniff"
    assert "max-age" in response.headers["Strict-Transport-Security"]


def test_unsafe_request_id_is_replaced(anonymous_client: TestClient) -> None:
    response = anonymous_client.get("/health", headers={"X-Request-ID": "bad id\nforged=1"})

    assert response.headers["X-Request-ID"] != "bad id\nforged=1"
    assert len(response.headers["X-Request-ID"]) == 32
