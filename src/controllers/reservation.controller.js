import { Router } from 'express'
import * as reservationService from '../services/reservation.service.js'

export const router = Router()

router.post('/concerts/:id/reservations', (req, res) => {
  const reservation = reservationService.reserve(
    req.params.id, req.body.category, req.body.quantity, req.get('x-buyer-id') ?? 'anonymous')
  res.status(201).json(reservation)
})

router.post('/reservations/:id/payment', (req, res) => {
  res.json(reservationService.pay(req.params.id))
})
