// Corrigé — Concert porte ses règles : 6 billets max, pas de survente, prix dynamique.
import { randomUUID } from 'node:crypto'
import { MAX_TICKETS, HOLD_MS, SURGE_THRESHOLD, SURGE_PERCENT, isActiveAt } from './rules.js'

export class Concert {
  constructor({ id, name, capacity, basePriceCents }) {
    this.id = id
    this.name = name
    this.capacity = capacity // { fosse: number, gradin: number }
    this.basePriceCents = basePriceCents
  }

  takenSeats(category, reservations, now) {
    return reservations
      .filter((r) => r.category === category && isActiveAt(r, now))
      .reduce((sum, r) => sum + r.quantity, 0)
  }

  priceFor(category, taken) {
    return taken / this.capacity[category] >= SURGE_THRESHOLD
      ? Math.round((this.basePriceCents * (100 + SURGE_PERCENT)) / 100)
      : this.basePriceCents
  }

  /** Décide d'une réservation. Ne fait aucun effet : renvoie une valeur. */
  reserve({ category, quantity, buyerId, reservations, now }) {
    if (!Number.isInteger(quantity) || quantity < 1) return { ok: false, reason: 'INVALID_QUANTITY' }
    if (quantity > MAX_TICKETS) return { ok: false, reason: 'TOO_MANY_TICKETS' }
    const capacity = this.capacity[category]
    if (capacity === undefined) return { ok: false, reason: 'UNKNOWN_CATEGORY' }

    const taken = this.takenSeats(category, reservations, now)
    if (taken + quantity > capacity) return { ok: false, reason: 'SOLD_OUT' }

    return {
      ok: true,
      reservation: {
        id: randomUUID(), concertId: this.id, category, quantity, buyerId, status: 'PENDING',
        unitPriceCents: this.priceFor(category, taken),
        expiresAt: new Date(now.getTime() + HOLD_MS),
        paidAt: null,
      },
    }
  }
}
