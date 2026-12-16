// Corrigé — le use case ne fait plus qu'orchestrer : charger, déléguer au modèle, sauver.

/** @param {{ store: import('./ports.js').ReservationStore, clock: import('./ports.js').Clock }} deps */
export function makeReserveTickets({ store, clock }) {
  return async function reserveTickets({ concertId, category, quantity, buyerId }) {
    const concert = await store.concertById(concertId)
    if (!concert) return { ok: false, reason: 'UNKNOWN_CONCERT' }

    const result = concert.reserve({
      category, quantity, buyerId, reservations: await store.reservationsFor(concertId), now: clock.now(),
    })
    if (result.ok) await store.save(result.reservation)
    return result
  }
}
