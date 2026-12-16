// Adapter driven en mémoire : respecte le contrat ReservationStore (src/domain/ports.js).

/**
 * @param {{ concerts?: import('../../domain/ports.js').Concert[] }} [initial]
 * @returns {import('../../domain/ports.js').ReservationStore}
 */
export function inMemoryReservationStore({ concerts = [] } = {}) {
  const concertsById = new Map(concerts.map((c) => [c.id, c]))
  const reservations = new Map()
  return {
    async concertById(id) { return concertsById.get(id) ?? null },
    async reservationsFor(concertId) { return [...reservations.values()].filter((r) => r.concertId === concertId) },
    async reservationById(id) { return reservations.get(id) ?? null },
    async save(reservation) { reservations.set(reservation.id, { ...reservation }) },
  }
}
