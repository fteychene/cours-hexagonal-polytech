//! Port driving « réserver ».
use super::model::{Category, Reservation};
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

/// Corrigé — le use case ne fait plus qu'orchestrer : charger, déléguer au modèle, sauver.
pub fn reserve_tickets(
    store: &mut dyn ReservationStore,
    clock: &dyn Clock,
    req: ReserveRequest,
) -> Result<Reservation, ReserveError> {
    let concert = store.concert_by_id(&req.concert_id)?.ok_or(ReserveError::UnknownConcert)?;
    let existing = store.reservations_for(&req.concert_id)?;
    let reservation = concert.reserve(req.category, req.quantity, &req.buyer_id, &existing, clock.now())?;
    store.save(&reservation)?;
    Ok(reservation)
}
