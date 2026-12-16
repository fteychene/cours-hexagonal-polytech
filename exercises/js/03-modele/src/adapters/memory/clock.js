// Horloge contrôlable : respecte le port Clock, et on peut la faire avancer.

/** @param {string} startIso ex. '2026-11-20T20:00:00Z' */
export function controllableClock(startIso) {
  let current = new Date(startIso)
  return {
    now() { return new Date(current) },
    advanceMinutes(minutes) { current = new Date(current.getTime() + minutes * 60_000) },
  }
}
