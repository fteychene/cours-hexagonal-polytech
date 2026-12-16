// Ces tests passent AVANT et doivent toujours passer APRÈS votre refactoring.
import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Concert } from '../src/domain/concert.js'
import { makeReserveTickets } from '../src/domain/reserve-tickets.js'
import { inMemoryReservationStore } from '../src/adapters/memory/reservation-store.js'
import { controllableClock } from '../src/adapters/memory/clock.js'

function setup() {
  const concert = new Concert({ id: 'c1', name: 'Test', capacity: { fosse: 10, gradin: 5 }, basePriceCents: 4500 })
  const store = inMemoryReservationStore({ concerts: [concert] })
  const clock = controllableClock('2026-11-20T20:00:00Z')
  return { clock, reserve: makeReserveTickets({ store, clock }) }
}

test('refuse plus de 6 billets', async () => {
  const { reserve } = setup()
  const result = await reserve({ concertId: 'c1', category: 'fosse', quantity: 7, buyerId: 'alice' })
  assert.deepEqual(result, { ok: false, reason: 'TOO_MANY_TICKETS' })
})

test('refuse la survente', async () => {
  const { reserve } = setup()
  await reserve({ concertId: 'c1', category: 'gradin', quantity: 4, buyerId: 'alice' })
  const result = await reserve({ concertId: 'c1', category: 'gradin', quantity: 2, buyerId: 'bob' })
  assert.deepEqual(result, { ok: false, reason: 'SOLD_OUT' })
})

test('majore le prix au-delà de 80 % de remplissage', async () => {
  const { reserve } = setup()
  await reserve({ concertId: 'c1', category: 'gradin', quantity: 4, buyerId: 'alice' }) // 4/5 = 80 %
  const { reservation } = await reserve({ concertId: 'c1', category: 'gradin', quantity: 1, buyerId: 'bob' })
  assert.equal(reservation.unitPriceCents, 5400)
})

test('une réservation expirée libère ses places', async () => {
  const { reserve, clock } = setup()
  await reserve({ concertId: 'c1', category: 'gradin', quantity: 5, buyerId: 'alice' })
  clock.advanceMinutes(10)
  const result = await reserve({ concertId: 'c1', category: 'gradin', quantity: 1, buyerId: 'bob' })
  assert.equal(result.ok, true)
})
