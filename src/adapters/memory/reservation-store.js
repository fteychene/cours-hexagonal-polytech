// Exercice 2 — TODO : un adapter de stockage EN MÉMOIRE.
// Il doit respecter le contrat ReservationStore décrit dans src/domain/ports.js.

/**
 * @param {{ concerts?: import('../../domain/ports.js').Concert[] }} [initial]
 * @returns {import('../../domain/ports.js').ReservationStore}
 */
export function inMemoryReservationStore(initial = {}) {
  return {
    async concertById(id) { throw new Error('TODO exercice 2') },
    async reservationsFor(concertId) { throw new Error('TODO exercice 2') },
    async reservationById(id) { throw new Error('TODO exercice 2') },
    async save(reservation) { throw new Error('TODO exercice 2') },
  }
}
