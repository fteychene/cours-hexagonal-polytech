import { test } from 'node:test'
import assert from 'node:assert/strict'
import { makeReserveTickets } from '../src/domain/reserve-tickets.js'
import { makePayReservation } from '../src/domain/pay-reservation.js'
import { inMemoryReservationStore } from '../src/adapters/memory/reservation-store.js'
import { controllableClock } from '../src/adapters/memory/clock.js'
import { recordingPayment, recordingNotifier } from '../src/adapters/memory/fakes.js'

// Exercice 2
// 1. Implémentez src/adapters/memory/reservation-store.js
// 2. Implémentez src/adapters/memory/clock.js
// 3. Remplacez les test.todo ci-dessous par de vrais tests. Lancez : npm run ex02:test
//
// Un concert pour vos tests :
const concert = { id: 'c1', name: 'Test', capacity: { fosse: 10, gradin: 5 }, basePriceCents: 4500 }

test.todo('une réservation payée avant 10 minutes est confirmée')
test.todo('une réservation non payée après 10 minutes ne peut plus être payée')
test.todo('bonus : une réservation expirée libère ses places')
