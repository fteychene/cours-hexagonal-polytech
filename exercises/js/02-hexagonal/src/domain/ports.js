// Les ports driven : ce dont le domaine a BESOIN du monde extérieur.
// En JavaScript, un port n'est qu'un contrat documenté (duck typing) :
// n'importe quel objet qui a ces méthodes fait l'affaire.

/**
 * @typedef {Object} ReservationStore
 * @property {(concertId: string) => Promise<Concert|null>} concertById
 * @property {(concertId: string) => Promise<Reservation[]>} reservationsFor
 * @property {(reservationId: string) => Promise<Reservation|null>} reservationById
 * @property {(reservation: Reservation) => Promise<void>} save   — crée ou met à jour
 */

/**
 * @typedef {Object} Clock
 * @property {() => Date} now
 */

/**
 * @typedef {Object} Payment
 * @property {(buyerId: string, amountCents: number) => Promise<void>} charge
 */

/**
 * @typedef {Object} Notifier
 * @property {(reservation: Reservation) => Promise<void>} reservationConfirmed
 */

/**
 * @typedef {Object} Concert
 * @property {string} id
 * @property {string} name
 * @property {{ fosse: number, gradin: number }} capacity
 * @property {number} basePriceCents
 */

/**
 * @typedef {Object} Reservation
 * @property {string} id
 * @property {string} concertId
 * @property {'fosse'|'gradin'} category
 * @property {number} quantity
 * @property {string} buyerId
 * @property {'PENDING'|'PAID'|'EXPIRED'} status
 * @property {number} unitPriceCents
 * @property {Date} expiresAt
 * @property {Date|null} paidAt
 */

export {}
