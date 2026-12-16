// Le « service métier », version controller / service / repository classique.
import { Concert } from '../models/concert.model.js'
import { Reservation } from '../models/reservation.model.js'
import { HttpError } from '../http/errors.js'

export function reserve(concertId, category, quantity, buyerId) {
  if (!Number.isInteger(quantity) || quantity < 1) throw new HttpError(400, 'Quantité invalide')
  if (quantity > 6) throw new HttpError(400, 'Max 6 billets')

  const concert = Concert.findById(concertId)
  if (!concert) throw new HttpError(404, 'Concert inconnu')
  const capacity = concert.capacity[category]
  if (capacity === undefined) throw new HttpError(400, 'Catégorie inconnue')

  const taken = concert.takenSeats(category)
  if (taken + quantity > capacity) throw new HttpError(409, 'Complet')

  // prix dynamique : +20 % au-delà de 80 % de remplissage
  const surge = taken / capacity >= 0.8
  const unitPriceCents = surge ? Math.round(concert.basePriceCents * 1.2) : concert.basePriceCents

  return Reservation.create({
    concertId, category, quantity, buyerId, status: 'PENDING', unitPriceCents,
    expiresAt: Date.now() + 10 * 60 * 1000,
  })
}

export function pay(reservationId) {
  const reservation = Reservation.findById(reservationId)
  if (!reservation) throw new HttpError(404, 'Réservation inconnue')
  if (reservation.status !== 'PENDING') throw new HttpError(409, `Réservation déjà ${reservation.status}`)
  if (reservation.expiresAt <= Date.now()) {
    reservation.status = 'EXPIRED'
    reservation.save()
    throw new HttpError(410, 'Réservation expirée')
  }

  // « appel » au prestataire de paiement
  console.log(`[paiement] ${reservation.quantity * reservation.unitPriceCents} cents débités pour ${reservation.buyerId}`)

  reservation.status = 'PAID'
  reservation.paidAt = Date.now()
  reservation.save()

  // « envoi » du mail de confirmation
  console.log(`[mail] confirmation envoyée à ${reservation.buyerId}`)
  return reservation
}
