# Corrigé — Exercice 1

## 1. Tester « pas plus de 6 billets » sans base

Voir `test/reserve.test.js`. On y arrive… en trichant : la base est ouverte dès l'import
(`db.js`), donc on la redirige vers `:memory:` avant un import dynamique. On a toujours
une base, juste une base jetable. Et l'assertion porte sur un **code HTTP** (400), pas
sur une règle métier.

## 2. Passer de SQLite à une API de billetterie externe

| Fichier | Pourquoi il bouge | Contient du métier ? |
|---|---|---|
| `src/db.js` | disparaît ou devient un client HTTP | non |
| `src/models/concert.model.js` | `findById`, `takenSeats` font du SQL | **oui** (« une réservation compte si payée ou en attente non expirée ») |
| `src/models/reservation.model.js` | `create`, `findById`, `save` font du SQL | non |
| `src/services/reservation.service.js` | appelle directement les modèles, dépend de leur forme | **oui** (6 billets, complet, prix dynamique, expiration) |
| `src/server.js` | seed via `Concert.create` | non |

Points à faire ressortir au débrief :
- La règle « qu'est-ce qui occupe une place ? » est **dans une requête SQL**.
- Le service lève des `HttpError` : le métier connaît aussi HTTP.
- `Date.now()` est appelé à trois endroits : impossible de tester l'expiration sans attendre.
