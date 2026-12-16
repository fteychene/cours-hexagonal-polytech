// Adapter driving : HTTP. La traduction métier → codes HTTP est ici, et seulement ici.
import { Router } from 'express'

const STATUS = {
  INVALID_QUANTITY: 400, TOO_MANY_TICKETS: 400, UNKNOWN_CATEGORY: 400,
  UNKNOWN_CONCERT: 404, UNKNOWN_RESERVATION: 404,
  SOLD_OUT: 409, NOT_PENDING: 409, EXPIRED: 410,
}

export function reservationRoutes({ reserveTickets, payReservation }) {
  const router = Router()

  router.post('/concerts/:id/reservations', async (req, res) => {
    const result = await reserveTickets({
      concertId: req.params.id, category: req.body.category,
      quantity: req.body.quantity, buyerId: req.get('x-buyer-id') ?? 'anonymous',
    })
    if (!result.ok) return res.status(STATUS[result.reason]).json({ error: result.reason })
    res.status(201).json(result.reservation)
  })

  router.post('/reservations/:id/payment', async (req, res) => {
    const result = await payReservation({ reservationId: req.params.id })
    if (!result.ok) return res.status(STATUS[result.reason]).json({ error: result.reason })
    res.json(result.reservation)
  })

  return router
}
