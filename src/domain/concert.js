// Exercice 3 — l'objet métier Concert.
// Pour l'instant, c'est un sac de données : toutes les règles sont dans reserve-tickets.js.

export class Concert {
  constructor({ id, name, capacity, basePriceCents }) {
    this.id = id
    this.name = name
    this.capacity = capacity // { fosse: number, gradin: number }
    this.basePriceCents = basePriceCents
  }
}
