use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::entities::{ConcertEntity, ReservationEntity};

pub struct ReservationRepository<'a> {
    conn: &'a Connection,
}

fn to_reservation(row: &Row) -> rusqlite::Result<ReservationEntity> {
    Ok(ReservationEntity {
        id: row.get("id")?,
        concert_id: row.get("concert_id")?,
        category: row.get("category")?,
        quantity: row.get("quantity")?,
        buyer_id: row.get("buyer_id")?,
        status: row.get("status")?,
        unit_price_cents: row.get("unit_price_cents")?,
        expires_at: row.get("expires_at")?,
        paid_at: row.get("paid_at")?,
    })
}

impl<'a> ReservationRepository<'a> {
    pub fn new(conn: &'a Connection) -> Self {
        Self { conn }
    }

    pub fn find_concert(&self, id: &str) -> rusqlite::Result<Option<ConcertEntity>> {
        self.conn
            .query_row("SELECT * FROM concerts WHERE id = ?1", params![id], |row| {
                Ok(ConcertEntity {
                    id: row.get("id")?,
                    name: row.get("name")?,
                    capacity_fosse: row.get("capacity_fosse")?,
                    capacity_gradin: row.get("capacity_gradin")?,
                    base_price_cents: row.get("base_price_cents")?,
                })
            })
            .optional()
    }

    pub fn taken_seats(&self, concert_id: &str, category: &str, now_ms: i64) -> rusqlite::Result<i64> {
        self.conn.query_row(
            "SELECT COALESCE(SUM(quantity), 0) FROM reservations
              WHERE concert_id = ?1 AND category = ?2
                AND (status = 'PAID' OR (status = 'PENDING' AND expires_at > ?3))",
            params![concert_id, category, now_ms],
            |row| row.get(0),
        )
    }

    pub fn find(&self, id: &str) -> rusqlite::Result<Option<ReservationEntity>> {
        self.conn
            .query_row("SELECT * FROM reservations WHERE id = ?1", params![id], to_reservation)
            .optional()
    }

    pub fn insert(&self, r: &ReservationEntity) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO reservations
               (id, concert_id, category, quantity, buyer_id, status, unit_price_cents, expires_at, paid_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![r.id, r.concert_id, r.category, r.quantity, r.buyer_id, r.status,
                    r.unit_price_cents, r.expires_at, r.paid_at],
        )?;
        Ok(())
    }

    pub fn update(&self, r: &ReservationEntity) -> rusqlite::Result<()> {
        self.conn.execute(
            "UPDATE reservations SET status = ?1, paid_at = ?2 WHERE id = ?3",
            params![r.status, r.paid_at, r.id],
        )?;
        Ok(())
    }
}
