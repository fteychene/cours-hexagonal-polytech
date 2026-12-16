// Adapters driven « de prod » : horloge système, paiement et mails simulés dans la console.

/** @type {import('../../domain/ports.js').Clock} */
export const systemClock = { now: () => new Date() }

/** @type {import('../../domain/ports.js').Payment} */
export const consolePayment = {
  async charge(buyerId, amountCents) { console.log(`[paiement] ${amountCents} cents débités pour ${buyerId}`) },
}

/** @type {import('../../domain/ports.js').Notifier} */
export const consoleNotifier = {
  async reservationConfirmed(r) { console.log(`[mail] confirmation envoyée à ${r.buyerId} (${r.id})`) },
}
