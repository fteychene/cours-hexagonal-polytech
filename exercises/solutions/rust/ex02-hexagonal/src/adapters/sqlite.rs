//! Adapter driven : stockage SQLite (rusqlite). Le seul fichier qui connaît SQL.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::domain::model::{Category, Concert, Reservation, Status};
use crate::domain::ports::{ReservationStore, StoreError};

const SCHEMA: &str = "
  CREATE TABLE IF NOT EXISTS concerts (
    id TEXT PRIMARY KEY, name TEXT NOT NULL,
    capacity_fosse INTEGER NOT NULL, capacity_gradin INTEGER NOT NULL,
    base_price_cents INTEGER NOT NULL);
  CREATE TABLE IF NOT EXISTS reservations (
    id TEXT PRIMARY KEY, concert_id TEXT NOT NULL REFERENCES concerts(id),
    category TEXT NOT NULL, quantity INTEGER NOT NULL, buyer_id TEXT NOT NULL,
    status TEXT NOT NULL, unit_price_cents INTEGER NOT NULL,
    expires_at INTEGER NOT NULL, paid_at INTEGER);";

pub struct SqliteStore {
    conn: Connection,
}

fn to_ms(t: SystemTime) -> i64 {
    t.duration_since(UNIX_EPOCH).unwrap().as_millis() as i64
}

fn from_ms(ms: i64) -> SystemTime {
    UNIX_EPOCH + Duration::from_millis(ms as u64)
}

fn status_str(s: Status) -> &'static str {
    match s {
        Status::Pending => "PENDING",
        Status::Paid => "PAID",
        Status::Expired => "EXPIRED",
    }
}

fn to_reservation(row: &Row) -> rusqlite::Result<Reservation> {
    let category: String = row.get("category")?;
    let status: String = row.get("status")?;
    Ok(Reservation {
        id: row.get("id")?,
        concert_id: row.get("concert_id")?,
        // une ligne incohérente en base est rejetée ICI, pas dans le métier
        category: Category::parse(&category).ok_or(rusqlite::Error::InvalidQuery)?,
        quantity: row.get("quantity")?,
        buyer_id: row.get("buyer_id")?,
        status: match status.as_str() {
            "PENDING" => Status::Pending,
            "PAID" => Status::Paid,
            "EXPIRED" => Status::Expired,
            _ => return Err(rusqlite::Error::InvalidQuery),
        },
        unit_price_cents: row.get::<_, i64>("unit_price_cents")? as u64,
        expires_at: from_ms(row.get("expires_at")?),
        paid_at: row.get::<_, Option<i64>>("paid_at")?.map(from_ms),
    })
}

fn err(e: rusqlite::Error) -> StoreError {
    StoreError(e.to_string())
}

impl SqliteStore {
    pub fn open(path: &str) -> rusqlite::Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute_batch(SCHEMA)?;
        Ok(Self { conn })
    }

    pub fn seed_demo_concert(&self) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO concerts VALUES ('c1', 'Concert de démo', 100, 50, 4500)",
            [],
        )?;
        Ok(())
    }
}

impl ReservationStore for SqliteStore {
    fn concert_by_id(&self, id: &str) -> Result<Option<Concert>, StoreError> {
        self.conn
            .query_row("SELECT * FROM concerts WHERE id = ?1", params![id], |row| {
                Ok(Concert {
                    id: row.get("id")?,
                    name: row.get("name")?,
                    capacity_fosse: row.get("capacity_fosse")?,
                    capacity_gradin: row.get("capacity_gradin")?,
                    base_price_cents: row.get::<_, i64>("base_price_cents")? as u64,
                })
            })
            .optional()
            .map_err(err)
    }

    fn reservations_for(&self, concert_id: &str) -> Result<Vec<Reservation>, StoreError> {
        let mut stmt = self.conn.prepare("SELECT * FROM reservations WHERE concert_id = ?1").map_err(err)?;
        let rows = stmt.query_map(params![concert_id], to_reservation).map_err(err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(err)
    }

    fn reservation_by_id(&self, id: &str) -> Result<Option<Reservation>, StoreError> {
        self.conn
            .query_row("SELECT * FROM reservations WHERE id = ?1", params![id], to_reservation)
            .optional()
            .map_err(err)
    }

    fn save(&mut self, r: &Reservation) -> Result<(), StoreError> {
        self.conn
            .execute(
                "INSERT OR REPLACE INTO reservations
                   (id, concert_id, category, quantity, buyer_id, status, unit_price_cents, expires_at, paid_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    r.id, r.concert_id, r.category.as_str(), r.quantity, r.buyer_id,
                    status_str(r.status), r.unit_price_cents as i64, to_ms(r.expires_at),
                    r.paid_at.map(to_ms)
                ],
            )
            .map(|_| ())
            .map_err(err)
    }
}
