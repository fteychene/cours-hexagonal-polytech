use rusqlite::Connection;

pub const SCHEMA: &str = "
  CREATE TABLE IF NOT EXISTS concerts (
    id               TEXT PRIMARY KEY,
    name             TEXT NOT NULL,
    capacity_fosse   INTEGER NOT NULL,
    capacity_gradin  INTEGER NOT NULL,
    base_price_cents INTEGER NOT NULL
  );
  CREATE TABLE IF NOT EXISTS reservations (
    id               TEXT PRIMARY KEY,
    concert_id       TEXT NOT NULL REFERENCES concerts(id),
    category         TEXT NOT NULL,
    quantity         INTEGER NOT NULL,
    buyer_id         TEXT NOT NULL,
    status           TEXT NOT NULL,      -- 'PENDING' | 'PAID' | 'EXPIRED'
    unit_price_cents INTEGER NOT NULL,
    expires_at       INTEGER NOT NULL,   -- epoch ms
    paid_at          INTEGER             -- epoch ms
  );";

pub fn open() -> Connection {
    let path = std::env::var("DB_FILE").unwrap_or_else(|_| "billetterie.sqlite".into());
    let conn = Connection::open(path).expect("ouverture de la base");
    conn.execute_batch(SCHEMA).expect("création du schéma");
    conn
}

pub fn seed(conn: &Connection) {
    conn.execute(
        "INSERT OR IGNORE INTO concerts VALUES ('c1', 'Concert de démo', 100, 50, 4500)",
        [],
    )
    .expect("seed");
}
