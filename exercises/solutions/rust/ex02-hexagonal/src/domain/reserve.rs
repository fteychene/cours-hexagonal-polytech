//! Port driving « réserver ».
use uuid::Uuid;

use super::model::*;
use super::ports::{Clock, ReservationStore, StoreError};

#[derive(Debug, Clone)]
pub struct ReserveRequest {
    pub concert_id: String,
    pub category: Category,
    pub quantity: u32,
    pub buyer_id: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ReserveError {
    InvalidQuantity,
    TooManyTickets,
    UnknownConcert,
    SoldOut,
    Store(String),
}

impl From<StoreError> for ReserveError {
    fn from(e: StoreError) -> Self {
        ReserveError::Store(e.0)
    }
}

pub fn reserve_tickets(
    store: &mut dyn ReservationStore,
    clock: &dyn Clock,
    req: ReserveRequest,
) -> Result<Reservation, ReserveError> {
    if req.quantity < 1 {
        return Err(ReserveError::InvalidQuantity);
    }
    if req.quantity > MAX_TICKETS {
        return Err(ReserveError::TooManyTickets);
    }

    let concert = store.concert_by_id(&req.concert_id)?.ok_or(ReserveError::UnknownConcert)?;
    let capacity = concert.capacity(req.category);

    let now = clock.now();
    let taken: u32 = store
        .reservations_for(&req.concert_id)?
        .iter()
        .filter(|r| r.category == req.category && is_active_at(r, now))
        .map(|r| r.quantity)
        .sum();
    if taken + req.quantity > capacity {
        return Err(ReserveError::SoldOut);
    }

    let surge = u64::from(taken) * 100 >= u64::from(capacity) * SURGE_THRESHOLD_PERCENT;
    let unit_price_cents = if surge {
        concert.base_price_cents * (100 + SURGE_PERCENT) / 100
    } else {
        concert.base_price_cents
    };

    let reservation = Reservation {
        id: Uuid::new_v4().to_string(),
        concert_id: req.concert_id,
        category: req.category,
        quantity: req.quantity,
        buyer_id: req.buyer_id,
        status: Status::Pending,
        unit_price_cents,
        expires_at: now + HOLD,
        paid_at: None,
    };
    store.save(&reservation)?;
    Ok(reservation)
}
