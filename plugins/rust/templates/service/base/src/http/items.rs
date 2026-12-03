use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};

use super::AppState;
use crate::domain::Item;
use crate::problem::ApiError;
use crate::validation;

#[derive(Debug, Deserialize)]
pub struct CreateItemRequest {
    name: String,
    quantity: i64,
}

#[derive(Debug, Serialize)]
pub struct ItemResponse {
    id: u64,
    name: String,
    quantity: u32,
}

impl From<Item> for ItemResponse {
    fn from(item: Item) -> Self {
        Self {
            id: item.id,
            name: item.name,
            quantity: item.quantity,
        }
    }
}

pub async fn create(
    State(state): State<AppState>,
    payload: Result<Json<CreateItemRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<ItemResponse>), ApiError> {
    let Json(request) =
        payload.map_err(|rejection| ApiError::MalformedBody(rejection.body_text()))?;
    let new_item =
        validation::validate(&request.name, request.quantity).map_err(ApiError::Validation)?;
    let item = state.items.create(new_item);
    tracing::info!(item_id = item.id, "item created");
    Ok((StatusCode::CREATED, Json(item.into())))
}
