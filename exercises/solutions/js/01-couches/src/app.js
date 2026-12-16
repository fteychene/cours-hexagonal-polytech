import express from 'express'
import { router } from './controllers/reservation.controller.js'
import { HttpError } from './http/errors.js'

export const app = express()
app.use(express.json())
app.use(router)
app.use((err, req, res, next) => {
  if (err instanceof HttpError) return res.status(err.status).json({ error: err.message })
  console.error(err)
  res.status(500).json({ error: 'Erreur interne' })
})
