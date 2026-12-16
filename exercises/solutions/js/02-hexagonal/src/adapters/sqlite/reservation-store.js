// Adapter driven : stockage SQLite (node:sqlite). Le seul fichier qui connaît SQL.
import { DatabaseSync } from 'node:sqlite'

export function openDatabase(file) {
  const db = new DatabaseSync(file)
  db.exec(`
    CREATE TABLE IF NOT EXISTS concerts (
      id TEXT PRIMARY KEY, name TEXT NOT NULL,
      capacity_fosse INTEGER NOT NULL, capacity_gradin INTEGER NOT NULL,
      base_price_cents INTEGER NOT NULL);
    CREATE TABLE IF NOT EXISTS reservations (
      id TEXT PRIMARY KEY, concert_id TEXT NOT NULL REFERENCES concerts(id),
      category TEXT NOT NULL, quantity INTEGER NOT NULL, buyer_id TEXT NOT NULL,
      status TEXT NOT NULL, unit_price_cents INTEGER NOT NULL,
      expires_at INTEGER NOT NULL, paid_at INTEGER);
  `)
  return db
}

const toConcert = (row) => ({
  id: row.id, name: row.name,
  capacity: { fosse: row.capacity_fosse, gradin: row.capacity_gradin },
  basePriceCents: row.base_price_cents,
})

const toReservation = (row) => ({
  id: row.id, concertId: row.concert_id, category: row.category, quantity: row.quantity,
  buyerId: row.buyer_id, status: row.status, unitPriceCents: row.unit_price_cents,
  expiresAt: new Date(row.expires_at), paidAt: row.paid_at === null ? null : new Date(row.paid_at),
})

/** @returns {import('../../domain/ports.js').ReservationStore} */
export function sqliteReservationStore(db) {
  return {
    async concertById(id) {
      const row = db.prepare('SELECT * FROM concerts WHERE id = ?').get(id)
      return row ? toConcert(row) : null
    },
    async reservationsFor(concertId) {
      return db.prepare('SELECT * FROM reservations WHERE concert_id = ?').all(concertId).map(toReservation)
    },
    async reservationById(id) {
      const row = db.prepare('SELECT * FROM reservations WHERE id = ?').get(id)
      return row ? toReservation(row) : null
    },
    async save(r) {
      db.prepare(`INSERT OR REPLACE INTO reservations
        (id, concert_id, category, quantity, buyer_id, status, unit_price_cents, expires_at, paid_at)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)`)
        .run(r.id, r.concertId, r.category, r.quantity, r.buyerId, r.status, r.unitPriceCents,
          r.expiresAt.getTime(), r.paidAt ? r.paidAt.getTime() : null)
    },
  }
}

export function seedDemoConcert(db) {
  db.prepare(`INSERT OR IGNORE INTO concerts VALUES ('c1', 'Concert de démo', 100, 50, 4500)`).run()
}
