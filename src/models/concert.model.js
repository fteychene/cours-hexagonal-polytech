// Entité « façon ORM » : un miroir de la table concerts.
import { db } from '../db.js'

export class Concert {
  constructor(row) {
    this.id = row.id
    this.name = row.name
    this.capacity = { fosse: row.capacity_fosse, gradin: row.capacity_gradin }
    this.basePriceCents = row.base_price_cents
  }

  static findById(id) {
    const row = db.prepare('SELECT * FROM concerts WHERE id = ?').get(id)
    return row ? new Concert(row) : null
  }

  static create({ id, name, capacity, basePriceCents }) {
    db.prepare('INSERT INTO concerts VALUES (?, ?, ?, ?, ?)')
      .run(id, name, capacity.fosse, capacity.gradin, basePriceCents)
    return Concert.findById(id)
  }

  takenSeats(category) {
    const row = db.prepare(`
      SELECT COALESCE(SUM(quantity), 0) AS taken
        FROM reservations
       WHERE concert_id = ? AND category = ?
         AND (status = 'PAID' OR (status = 'PENDING' AND expires_at > ?))`)
      .get(this.id, category, Date.now())
    return row.taken
  }
}
