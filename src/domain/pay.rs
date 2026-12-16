//! Port driving « payer ».
use super::model::*;
use super::ports::{Clock, Notifier, Payment, ReservationStore, StoreError};

#[derive(Debug, Clone, PartialEq)]
pub enum PayError {
    UnknownReservation,
    NotPending,
    Expired,
    PaymentFailed(String),
    Store(String),
}

impl From<StoreError> for PayError {
    fn from(e: StoreError) -> Self {
        PayError::Store(e.0)
    }
}

pub fn pay_reservation(
    store: &mut dyn ReservationStore,
    clock: &dyn Clock,
    payment: &mut dyn Payment,
    notifier: &mut dyn Notifier,
    reservation_id: &str,
) -> Result<Reservation, PayError> {
    let mut reservation = store.reservation_by_id(reservation_id)?.ok_or(PayError::UnknownReservation)?;
    if reservation.status != Status::Pending {
        return Err(PayError::NotPending);
    }

    let now = clock.now();
    if now >= reservation.expires_at {
        reservation.status = Status::Expired;
        store.save(&reservation)?;
        return Err(PayError::Expired);
    }

    payment
        .charge(&reservation.buyer_id, u64::from(reservation.quantity) * reservation.unit_price_cents)
        .map_err(|e| PayError::PaymentFailed(e.0))?;
    reservation.status = Status::Paid;
    reservation.paid_at = Some(now);
    store.save(&reservation)?;
    notifier.reservation_confirmed(&reservation);
    Ok(reservation)
}
