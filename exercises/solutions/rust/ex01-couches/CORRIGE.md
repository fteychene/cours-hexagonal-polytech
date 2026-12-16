# Corrigé — Exercice 1 (Rust)

## 1. Tester « pas plus de 6 billets » sans base

Voir `tests/reserve.rs`. On y arrive… en trichant : le service exige une `&Connection`.
On lui donne une base `Connection::open_in_memory()` + le schéma : on a toujours
une base, juste une base jetable. Et l'assertion porte sur un **code HTTP** (`400`),
pas sur une règle métier.

## 2. Passer de SQLite à une API de billetterie externe

| Fichier | Pourquoi il bouge | Contient du métier ? |
|---|---|---|
| `src/db.rs` | disparaît ou devient un client HTTP | non |
| `src/repositories/reservation_repository.rs` | `find_concert`, `taken_seats`, `insert`… font du SQL | **oui** (« une réservation compte si payée ou en attente non expirée », dans la requête SQL) |
| `src/entities.rs` | les entités sont le miroir des tables | non |
| `src/services/reservation_service.rs` | prend une `&Connection`, manipule les entités de table | **oui** (6 billets, complet, prix dynamique, expiration) |
| `src/controllers/…`, `src/main.rs` | l'état partagé est une `Connection` | non |

Points à faire ressortir au débrief :
- La règle « qu'est-ce qui occupe une place ? » est **dans une requête SQL**.
- Le service renvoie des `(StatusCode, String)` : le métier connaît aussi HTTP.
- `SystemTime::now()` est appelé dans le service : impossible de tester l'expiration sans attendre.
