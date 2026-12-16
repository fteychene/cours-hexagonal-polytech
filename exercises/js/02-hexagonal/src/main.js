// Configurateur (composition root) : le seul fichier qui connaît à la fois le domaine ET les adapters.
import express from 'express'
import { makeReserveTickets } from './domain/reserve-tickets.js'
import { makePayReservation } from './domain/pay-reservation.js'
import { openDatabase, sqliteReservationStore, seedDemoConcert } from './adapters/sqlite/reservation-store.js'
import { systemClock, consolePayment, consoleNotifier } from './adapters/system/index.js'
import { reservationRoutes } from './adapters/http/routes.js'

const db = openDatabase(new URL('../billetterie.sqlite', import.meta.url).pathname)
seedDemoConcert(db)
const store = sqliteReservationStore(db)

const reserveTickets = makeReserveTickets({ store, clock: systemClock })
const payReservation = makePayReservation({ store, clock: systemClock, payment: consolePayment, notifier: consoleNotifier })

const app = express()
app.use(express.json())
app.use(reservationRoutes({ reserveTickets, payReservation }))
const port = Number(process.env.PORT ?? 3000)
app.listen(port, () => console.log(`Billetterie (hexagonale) sur http://localhost:${port}`))
