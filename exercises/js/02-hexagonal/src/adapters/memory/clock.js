// Exercice 2 — TODO : une horloge CONTRÔLABLE.
// Elle respecte le port Clock (une méthode now()), et on doit pouvoir la faire avancer.

/** @param {string} startIso ex. '2026-11-20T20:00:00Z' */
export function controllableClock(startIso) {
  return {
    now() { throw new Error('TODO exercice 2') },
    advanceMinutes(minutes) { throw new Error('TODO exercice 2') },
  }
}
