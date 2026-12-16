import { test } from 'node:test'
import assert from 'node:assert/strict'

// Corrigé (un parmi d'autres) — et c'est justement le problème.
//
// Importer le service importe les modèles, qui importent db.js, qui OUVRE la base
// (et crée le fichier billetterie.sqlite s'il n'existe pas). Impossible d'y échapper
// sans bricolage : variable d'environnement posée AVANT l'import, import dynamique…
// Les alternatives (mocker les modules de l'ORM) sont encore plus fragiles.
process.env.DB_FILE = ':memory:'
const { reserve } = await import('../src/services/reservation.service.js')

test('refuse une commande de 7 billets', () => {
  // On teste une règle métier… en vérifiant un code HTTP.
  assert.throws(() => reserve('c1', 'fosse', 7, 'alice'), { status: 400, message: 'Max 6 billets' })
})
