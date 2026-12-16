// Port driving « payer ».

/**
 * @param {{
 *   store: import('./ports.js').ReservationStore,
 *   clock: import('./ports.js').Clock,
 *   payment: import('./ports.js').Payment,
 *   notifier: import('./ports.js').Notifier,
 * }} deps
 */
export function makePayReservation({ store, clock, payment, notifier }) {
  return async function payReservation({ reservationId }) {
    const reservation = await store.reservationById(reservationId)
    if (!reservation) return { ok: false, reason: 'UNKNOWN_RESERVATION' }
    if (reservation.status !== 'PENDING') return { ok: false, reason: 'NOT_PENDING' }

    const now = clock.now()
    if (now >= reservation.expiresAt) {
      await store.save({ ...reservation, status: 'EXPIRED' })
      return { ok: false, reason: 'EXPIRED' }
    }

    await payment.charge(reservation.buyerId, reservation.quantity * reservation.unitPriceCents)
    const paid = { ...reservation, status: 'PAID', paidAt: now }
    await store.save(paid)
    await notifier.reservationConfirmed(paid)
    return { ok: true, reservation: paid }
  }
}
