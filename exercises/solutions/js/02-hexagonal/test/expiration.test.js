import { test } from 'node:test'
import assert from 'node:assert/strict'
import { makeReserveTickets } from '../src/domain/reserve-tickets.js'
import { makePayReservation } from '../src/domain/pay-reservation.js'
import { inMemoryReservationStore } from '../src/adapters/memory/reservation-store.js'
import { controllableClock } from '../src/adapters/memory/clock.js'
import { recordingPayment, recordingNotifier } from '../src/adapters/memory/fakes.js'

const concert = { id: 'c1', name: 'Test', capacity: { fosse: 10, gradin: 5 }, basePriceCents: 4500 }

function setup() {
  const store = inMemoryReservationStore({ concerts: [concert] })
  const clock = controllableClock('2026-11-20T20:00:00Z')
  const payment = recordingPayment()
  const notifier = recordingNotifier()
  return {
    clock, payment, notifier,
    reserve: makeReserveTickets({ store, clock }),
    pay: makePayReservation({ store, clock, payment, notifier }),
  }
}

test('une réservation payée avant 10 minutes est confirmée', async () => {
  const { reserve, pay, clock, payment, notifier } = setup()
  const { reservation } = await reserve({ concertId: 'c1', category: 'fosse', quantity: 2, buyerId: 'alice' })

  clock.advanceMinutes(9)
  const result = await pay({ reservationId: reservation.id })

  assert.equal(result.ok, true)
  assert.equal(result.reservation.status, 'PAID')
  assert.deepEqual(payment.charges, [{ buyerId: 'alice', amountCents: 9000 }])
  assert.equal(notifier.confirmed.length, 1)
})

test('une réservation non payée après 10 minutes ne peut plus être payée', async () => {
  const { reserve, pay, clock, payment } = setup()
  const { reservation } = await reserve({ concertId: 'c1', category: 'fosse', quantity: 2, buyerId: 'alice' })

  clock.advanceMinutes(10)
  const result = await pay({ reservationId: reservation.id })

  assert.deepEqual(result, { ok: false, reason: 'EXPIRED' })
  assert.deepEqual(payment.charges, [])
})

test('bonus : une réservation expirée libère ses places', async () => {
  const { reserve, clock } = setup()
  await reserve({ concertId: 'c1', category: 'gradin', quantity: 5, buyerId: 'alice' })

  const full = await reserve({ concertId: 'c1', category: 'gradin', quantity: 1, buyerId: 'bob' })
  assert.deepEqual(full, { ok: false, reason: 'SOLD_OUT' })

  clock.advanceMinutes(10)
  const again = await reserve({ concertId: 'c1', category: 'gradin', quantity: 1, buyerId: 'bob' })
  assert.equal(again.ok, true)
})
