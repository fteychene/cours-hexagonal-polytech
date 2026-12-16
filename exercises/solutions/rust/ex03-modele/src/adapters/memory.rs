//! Adapters driven en mémoire : stockage et horloge contrôlable, pour les tests.
use std::collections::HashMap;
use std::time::{Duration, SystemTime};

use crate::domain::model::{Concert, Reservation};
use crate::domain::ports::{Clock, ReservationStore, StoreError};

pub struct InMemoryStore {
    concerts: HashMap<String, Concert>,
    reservations: HashMap<String, Reservation>,
}

impl InMemoryStore {
    pub fn new(concerts: Vec<Concert>) -> Self {
        Self {
            concerts: concerts.into_iter().map(|c| (c.id.clone(), c)).collect(),
            reservations: HashMap::new(),
        }
    }
}

impl ReservationStore for InMemoryStore {
    fn concert_by_id(&self, id: &str) -> Result<Option<Concert>, StoreError> {
        Ok(self.concerts.get(id).cloned())
    }

    fn reservations_for(&self, concert_id: &str) -> Result<Vec<Reservation>, StoreError> {
        Ok(self.reservations.values().filter(|r| r.concert_id == concert_id).cloned().collect())
    }

    fn reservation_by_id(&self, id: &str) -> Result<Option<Reservation>, StoreError> {
        Ok(self.reservations.get(id).cloned())
    }

    fn save(&mut self, reservation: &Reservation) -> Result<(), StoreError> {
        self.reservations.insert(reservation.id.clone(), reservation.clone());
        Ok(())
    }
}

pub struct ControllableClock {
    current: SystemTime,
}

impl ControllableClock {
    pub fn starting_at(start: SystemTime) -> Self {
        Self { current: start }
    }

    pub fn advance_minutes(&mut self, minutes: u64) {
        self.current += Duration::from_secs(minutes * 60);
    }
}

impl Clock for ControllableClock {
    fn now(&self) -> SystemTime {
        self.current
    }
}
