// Entité « façon ORM » : un miroir de la table reservations. Aucun comportement métier.
import { randomUUID } from 'node:crypto'
import { db } from '../db.js'

export class Reservation {
  constructor(row) {
    this.id = row.id
    this.concertId = row.concert_id
    this.category = row.category
    this.quantity = row.quantity
    this.buyerId = row.buyer_id
    this.status = row.status
    this.unitPriceCents = row.unit_price_cents
    this.expiresAt = row.expires_at
    this.paidAt = row.paid_at
  }

  static findById(id) {
    const row = db.prepare('SELECT * FROM reservations WHERE id = ?').get(id)
    return row ? new Reservation(row) : null
  }

  static create(f) {
    const id = randomUUID()
    db.prepare(`INSERT INTO reservations
      (id, concert_id, category, quantity, buyer_id, status, unit_price_cents, expires_at, paid_at)
      VALUES (?, ?, ?, ?, ?, ?, ?, ?, NULL)`)
      .run(id, f.concertId, f.category, f.quantity, f.buyerId, f.status, f.unitPriceCents, f.expiresAt)
    return Reservation.findById(id)
  }

  save() {
    db.prepare('UPDATE reservations SET status = ?, paid_at = ? WHERE id = ?')
      .run(this.status, this.paidAt ?? null, this.id)
  }
}
