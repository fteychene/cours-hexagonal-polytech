//! Adapter driving : HTTP (axum). La traduction métier → codes HTTP est ici, et seulement ici.
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::domain::model::{Category, Reservation, Status};
use crate::domain::pay::{PayError, pay_reservation};
use crate::domain::ports::{Clock, Notifier, Payment, ReservationStore};
use crate::domain::reserve::{ReserveError, ReserveRequest, reserve_tickets};

/// Les adapters driven branchés par le configurateur (main.rs).
pub struct App {
    pub store: Box<dyn ReservationStore + Send>,
    pub clock: Box<dyn Clock + Send>,
    pub payment: Box<dyn Payment + Send>,
    pub notifier: Box<dyn Notifier + Send>,
}

type Shared = Arc<Mutex<App>>;

pub fn router(app: App) -> Router {
    Router::new()
        .route("/concerts/{id}/reservations", post(reserve))
        .route("/reservations/{id}/payment", post(pay))
        .with_state(Arc::new(Mutex::new(app)))
}

#[derive(Deserialize)]
struct ReserveBody {
    category: String,
    quantity: u32,
}

#[derive(Serialize)]
struct ReservationDto {
    id: String,
    concert_id: String,
    category: &'static str,
    quantity: u32,
    buyer_id: String,
    status: &'static str,
    unit_price_cents: u64,
    expires_at_ms: u128,
    paid_at_ms: Option<u128>,
}

fn ms(t: SystemTime) -> u128 {
    t.duration_since(UNIX_EPOCH).unwrap().as_millis()
}

impl From<Reservation> for ReservationDto {
    fn from(r: Reservation) -> Self {
        Self {
            id: r.id,
            concert_id: r.concert_id,
            category: r.category.as_str(),
            quantity: r.quantity,
            buyer_id: r.buyer_id,
            status: match r.status {
                Status::Pending => "PENDING",
                Status::Paid => "PAID",
                Status::Expired => "EXPIRED",
            },
            unit_price_cents: r.unit_price_cents,
            expires_at_ms: ms(r.expires_at),
            paid_at_ms: r.paid_at.map(ms),
        }
    }
}

fn error(status: StatusCode, code: &str) -> Response {
    (status, Json(json!({ "error": code }))).into_response()
}

async fn reserve(
    State(app): State<Shared>,
    Path(concert_id): Path<String>,
    headers: HeaderMap,
    Json(body): Json<ReserveBody>,
) -> Response {
    let Some(category) = Category::parse(&body.category) else {
        return error(StatusCode::BAD_REQUEST, "UNKNOWN_CATEGORY");
    };
    let buyer_id = headers.get("x-buyer-id").and_then(|v| v.to_str().ok()).unwrap_or("anonymous");
    let req = ReserveRequest { concert_id, category, quantity: body.quantity, buyer_id: buyer_id.into() };

    let mut guard = app.lock().unwrap();
    let app = &mut *guard;
    match reserve_tickets(app.store.as_mut(), app.clock.as_ref(), req) {
        Ok(r) => (StatusCode::CREATED, Json(ReservationDto::from(r))).into_response(),
        Err(ReserveError::InvalidQuantity) => error(StatusCode::BAD_REQUEST, "INVALID_QUANTITY"),
        Err(ReserveError::TooManyTickets) => error(StatusCode::BAD_REQUEST, "TOO_MANY_TICKETS"),
        Err(ReserveError::UnknownConcert) => error(StatusCode::NOT_FOUND, "UNKNOWN_CONCERT"),
        Err(ReserveError::SoldOut) => error(StatusCode::CONFLICT, "SOLD_OUT"),
        Err(ReserveError::Store(_)) => error(StatusCode::INTERNAL_SERVER_ERROR, "STORE"),
    }
}

async fn pay(State(app): State<Shared>, Path(reservation_id): Path<String>) -> Response {
    let mut guard = app.lock().unwrap();
    let app = &mut *guard;
    match pay_reservation(
        app.store.as_mut(),
        app.clock.as_ref(),
        app.payment.as_mut(),
        app.notifier.as_mut(),
        &reservation_id,
    ) {
        Ok(r) => Json(ReservationDto::from(r)).into_response(),
        Err(PayError::UnknownReservation) => error(StatusCode::NOT_FOUND, "UNKNOWN_RESERVATION"),
        Err(PayError::NotPending) => error(StatusCode::CONFLICT, "NOT_PENDING"),
        Err(PayError::Expired) => error(StatusCode::GONE, "EXPIRED"),
        Err(PayError::PaymentFailed(_)) => error(StatusCode::PAYMENT_REQUIRED, "PAYMENT_FAILED"),
        Err(PayError::Store(_)) => error(StatusCode::INTERNAL_SERVER_ERROR, "STORE"),
    }
}
