//! Les ports driven : ce dont le domaine a BESOIN du monde extérieur.
//! En Rust, un port est un trait : le compilateur refuse tout adapter qui ne le respecte pas.
use std::time::SystemTime;

use super::model::{Concert, Reservation};

#[derive(Debug, Clone, PartialEq)]
pub struct StoreError(pub String);

#[derive(Debug, Clone, PartialEq)]
pub struct PaymentError(pub String);

pub trait ReservationStore {
    fn concert_by_id(&self, id: &str) -> Result<Option<Concert>, StoreError>;
    fn reservations_for(&self, concert_id: &str) -> Result<Vec<Reservation>, StoreError>;
    fn reservation_by_id(&self, id: &str) -> Result<Option<Reservation>, StoreError>;
    /// Crée ou met à jour.
    fn save(&mut self, reservation: &Reservation) -> Result<(), StoreError>;
}

pub trait Clock {
    fn now(&self) -> SystemTime;
}

pub trait Payment {
    fn charge(&mut self, buyer_id: &str, amount_cents: u64) -> Result<(), PaymentError>;
}

pub trait Notifier {
    fn reservation_confirmed(&mut self, reservation: &Reservation);
}
