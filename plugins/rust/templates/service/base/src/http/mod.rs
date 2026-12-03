//! HTTP layer: routing, extraction and response mapping. No business rules here.

mod health;
mod items;
mod logging;

use std::sync::Arc;

use axum::routing::{get, post};
use axum::{Router, middleware};

use crate::domain::ItemService;
use crate::problem::ApiError;

#[derive(Debug, Clone, Default)]
pub struct AppState {
    pub items: Arc<ItemService>,
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health::health))
        .route("/v1/items", post(items::create))
        .fallback(not_found)
        .layer(middleware::from_fn(logging::log_requests))
        .with_state(state)
}

async fn not_found() -> ApiError {
    ApiError::NotFound
}
