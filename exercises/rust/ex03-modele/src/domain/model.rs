use std::time::{Duration, SystemTime};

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

/// Exercice 3 — l'objet métier Concert.
/// Pour l'instant, c'est un sac de données : toutes les règles sont dans reserve.rs.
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
