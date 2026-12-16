// Fournis : faux paiement et fausses notifications qui ENREGISTRENT les appels.

export function recordingPayment() {
  const charges = []
  return { charges, async charge(buyerId, amountCents) { charges.push({ buyerId, amountCents }) } }
}

export function recordingNotifier() {
  const confirmed = []
  return { confirmed, async reservationConfirmed(reservation) { confirmed.push(reservation) } }
}
