use std::sync::{Arc, Mutex};

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use axum::{Json, Router};
use rusqlite::Connection;
use serde::Deserialize;

use crate::entities::ReservationEntity;
use crate::services::reservation_service;

#[derive(Clone)]
pub struct AppState {
    pub db: Arc<Mutex<Connection>>,
}

#[derive(Deserialize)]
pub struct ReserveBody {
    pub category: String,
    pub quantity: i64,
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/concerts/{id}/reservations", post(reserve))
        .route("/reservations/{id}/payment", post(pay))
        .with_state(state)
}

async fn reserve(
    State(state): State<AppState>,
    Path(concert_id): Path<String>,
    headers: HeaderMap,
    Json(body): Json<ReserveBody>,
) -> Result<(StatusCode, Json<ReservationEntity>), (StatusCode, String)> {
    let buyer = headers.get("x-buyer-id").and_then(|v| v.to_str().ok()).unwrap_or("anonymous");
    let conn = state.db.lock().unwrap();
    reservation_service::reserve(&conn, &concert_id, &body.category, body.quantity, buyer)
        .map(|r| (StatusCode::CREATED, Json(r)))
}

async fn pay(
    State(state): State<AppState>,
    Path(reservation_id): Path<String>,
) -> Result<Json<ReservationEntity>, (StatusCode, String)> {
    let conn = state.db.lock().unwrap();
    reservation_service::pay(&conn, &reservation_id).map(Json)
}
