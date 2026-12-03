from fastapi.testclient import TestClient


def test_create_then_get_item(client: TestClient) -> None:
    created = client.post("/items", json={"name": "  widget ", "quantity": 3})

    assert created.status_code == 201
    item = created.json()
    assert item["name"] == "widget"
    assert client.get(f"/items/{item['id']}").json() == item


def test_get_missing_item_is_404_problem(client: TestClient) -> None:
    response = client.get("/items/missing")

    assert response.status_code == 404
    assert response.json()["detail"] == "Item missing not found"


def test_list_is_paginated(client: TestClient) -> None:
    for number in range(5):
        client.post("/items", json={"name": f"item-{number}", "quantity": number})

    page = client.get("/items", params={"offset": 1, "limit": 2}).json()

    assert [item["name"] for item in page] == ["item-1", "item-2"]


def test_pagination_limit_is_bounded(client: TestClient) -> None:
    assert client.get("/items", params={"limit": 1000}).status_code == 422
