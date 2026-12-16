use std::time::{Duration, SystemTime};

use uuid::Uuid;

use super::reserve::ReserveError;

pub const MAX_TICKETS: u32 = 6;
pub const HOLD: Duration = Duration::from_secs(10 * 60);
pub const SURGE_THRESHOLD_PERCENT: u64 = 80; // à partir de 80 % de remplissage…
pub const SURGE_PERCENT: u64 = 20; // … le prix augmente de 20 %

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
    Fosse,
    Gradin,
}

impl Category {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "fosse" => Some(Category::Fosse),
            "gradin" => Some(Category::Gradin),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Category::Fosse => "fosse",
            Category::Gradin => "gradin",
        }
    }
}

/// Corrigé — Concert porte ses règles : 6 billets max, pas de survente, prix dynamique.
#[derive(Debug, Clone, PartialEq)]
pub struct Concert {
    pub id: String,
    pub name: String,
    pub capacity_fosse: u32,
    pub capacity_gradin: u32,
    pub base_price_cents: u64,
}

impl Concert {
    pub fn capacity(&self, category: Category) -> u32 {
        match category {
            Category::Fosse => self.capacity_fosse,
            Category::Gradin => self.capacity_gradin,
        }
    }

    pub fn taken_seats(&self, category: Category, existing: &[Reservation], now: SystemTime) -> u32 {
        existing
            .iter()
            .filter(|r| r.category == category && is_active_at(r, now))
            .map(|r| r.quantity)
            .sum()
    }

    pub fn price_for(&self, category: Category, taken: u32) -> u64 {
        let surge = u64::from(taken) * 100 >= u64::from(self.capacity(category)) * SURGE_THRESHOLD_PERCENT;
        if surge {
            self.base_price_cents * (100 + SURGE_PERCENT) / 100
        } else {
            self.base_price_cents
        }
    }

    /// Décide d'une réservation. Ne fait aucun effet : renvoie une valeur.
    pub fn reserve(
        &self,
        category: Category,
        quantity: u32,
        buyer_id: &str,
        existing: &[Reservation],
        now: SystemTime,
    ) -> Result<Reservation, ReserveError> {
        if quantity < 1 {
            return Err(ReserveError::InvalidQuantity);
        }
        if quantity > MAX_TICKETS {
            return Err(ReserveError::TooManyTickets);
        }
        let taken = self.taken_seats(category, existing, now);
        if taken + quantity > self.capacity(category) {
            return Err(ReserveError::SoldOut);
        }
        Ok(Reservation {
            id: Uuid::new_v4().to_string(),
            concert_id: self.id.clone(),
            category,
            quantity,
            buyer_id: buyer_id.to_string(),
            status: Status::Pending,
            unit_price_cents: self.price_for(category, taken),
            expires_at: now + HOLD,
            paid_at: None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Pending,
    Paid,
    Expired,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Reservation {
    pub id: String,
    pub concert_id: String,
    pub category: Category,
    pub quantity: u32,
    pub buyer_id: String,
    pub status: Status,
    pub unit_price_cents: u64,
    pub expires_at: SystemTime,
    pub paid_at: Option<SystemTime>,
}

/// Une réservation compte dans le remplissage si elle est payée, ou en attente et pas encore expirée.
pub fn is_active_at(reservation: &Reservation, now: SystemTime) -> bool {
    match reservation.status {
        Status::Paid => true,
        Status::Pending => now < reservation.expires_at,
        Status::Expired => false,
    }
}
