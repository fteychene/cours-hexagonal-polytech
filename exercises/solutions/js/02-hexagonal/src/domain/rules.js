export const MAX_TICKETS = 6
export const HOLD_MS = 10 * 60 * 1000
export const SURGE_THRESHOLD = 0.8 // à partir de 80 % de remplissage…
export const SURGE_PERCENT = 20    // … le prix augmente de 20 %

/** Une réservation compte dans le remplissage si elle est payée, ou en attente et pas encore expirée. */
export const isActiveAt = (reservation, now) =>
  reservation.status === 'PAID' || (reservation.status === 'PENDING' && now < reservation.expiresAt)
