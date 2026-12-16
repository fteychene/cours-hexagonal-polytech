//! Exercice 2 — TODO : un adapter de stockage EN MÉMOIRE et une horloge CONTRÔLABLE.
use std::time::SystemTime;

use crate::domain::model::{Concert, Reservation};
use crate::domain::ports::{Clock, ReservationStore, StoreError};

pub struct InMemoryStore {
    // TODO exercice 2 : de quoi avez-vous besoin pour stocker concerts et réservations ?
}

impl InMemoryStore {
    pub fn new(_concerts: Vec<Concert>) -> Self {
        todo!("exercice 2")
    }
}

impl ReservationStore for InMemoryStore {
    fn concert_by_id(&self, _id: &str) -> Result<Option<Concert>, StoreError> {
        todo!("exercice 2")
    }

    fn reservations_for(&self, _concert_id: &str) -> Result<Vec<Reservation>, StoreError> {
        todo!("exercice 2")
    }

    fn reservation_by_id(&self, _id: &str) -> Result<Option<Reservation>, StoreError> {
        todo!("exercice 2")
    }

    fn save(&mut self, _reservation: &Reservation) -> Result<(), StoreError> {
        todo!("exercice 2")
    }
}

pub struct ControllableClock {
    // TODO exercice 2
}

impl ControllableClock {
    pub fn starting_at(_start: SystemTime) -> Self {
        todo!("exercice 2")
    }

    pub fn advance_minutes(&mut self, _minutes: u64) {
        todo!("exercice 2")
    }
}

impl Clock for ControllableClock {
    fn now(&self) -> SystemTime {
        todo!("exercice 2")
    }
}
