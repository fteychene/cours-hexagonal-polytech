// Port driving « réserver ».
import { randomUUID } from 'node:crypto'
import { MAX_TICKETS, HOLD_MS, SURGE_THRESHOLD, SURGE_PERCENT, isActiveAt } from './rules.js'

/** @param {{ store: import('./ports.js').ReservationStore, clock: import('./ports.js').Clock }} deps */
export function makeReserveTickets({ store, clock }) {
  return async function reserveTickets({ concertId, category, quantity, buyerId }) {
    if (!Number.isInteger(quantity) || quantity < 1) return { ok: false, reason: 'INVALID_QUANTITY' }
    if (quantity > MAX_TICKETS) return { ok: false, reason: 'TOO_MANY_TICKETS' }

    const concert = await store.concertById(concertId)
    if (!concert) return { ok: false, reason: 'UNKNOWN_CONCERT' }
    const capacity = concert.capacity[category]
    if (capacity === undefined) return { ok: false, reason: 'UNKNOWN_CATEGORY' }

    const now = clock.now()
    const taken = (await store.reservationsFor(concertId))
      .filter((r) => r.category === category && isActiveAt(r, now))
      .reduce((sum, r) => sum + r.quantity, 0)
    if (taken + quantity > capacity) return { ok: false, reason: 'SOLD_OUT' }

    const surge = taken / capacity >= SURGE_THRESHOLD
    const reservation = {
      id: randomUUID(), concertId, category, quantity, buyerId, status: 'PENDING',
      unitPriceCents: surge
        ? Math.round((concert.basePriceCents * (100 + SURGE_PERCENT)) / 100)
        : concert.basePriceCents,
      expiresAt: new Date(now.getTime() + HOLD_MS),
      paidAt: null,
    }
    await store.save(reservation)
    return { ok: true, reservation }
  }
}
