//! Entités « miroir de la table ». Aucun comportement métier.
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct ConcertEntity {
    pub id: String,
    pub name: String,
    pub capacity_fosse: i64,
    pub capacity_gradin: i64,
    pub base_price_cents: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReservationEntity {
    pub id: String,
    pub concert_id: String,
    pub category: String,
    pub quantity: i64,
    pub buyer_id: String,
    pub status: String, // "PENDING" | "PAID" | "EXPIRED"
    pub unit_price_cents: i64,
    pub expires_at: i64,
    pub paid_at: Option<i64>,
}
