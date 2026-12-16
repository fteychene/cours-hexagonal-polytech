// Corrigé — ces tests n'ont besoin d'AUCUN adapter : ni store, ni horloge, ni async.
import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Concert } from '../src/domain/concert.js'

const concert = new Concert({ id: 'c1', name: 'Test', capacity: { fosse: 10, gradin: 5 }, basePriceCents: 4500 })
const now = new Date('2026-11-20T20:00:00Z')

test('Concert refuse plus de 6 billets', () => {
  const result = concert.reserve({ category: 'fosse', quantity: 7, buyerId: 'alice', reservations: [], now })
  assert.deepEqual(result, { ok: false, reason: 'TOO_MANY_TICKETS' })
})

test('Concert refuse la survente', () => {
  const existing = [{ category: 'gradin', quantity: 5, status: 'PAID' }]
  const result = concert.reserve({ category: 'gradin', quantity: 1, buyerId: 'bob', reservations: existing, now })
  assert.deepEqual(result, { ok: false, reason: 'SOLD_OUT' })
})

test('Concert majore le prix au-delà de 80 %', () => {
  const existing = [{ category: 'gradin', quantity: 4, status: 'PAID' }]
  const result = concert.reserve({ category: 'gradin', quantity: 1, buyerId: 'bob', reservations: existing, now })
  assert.equal(result.reservation.unitPriceCents, 5400)
})
