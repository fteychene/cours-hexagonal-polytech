# Exercice 4 — Ranger la billetterie dans les cercles (~10 min)

Pas de code à écrire : on reprend la billetterie hexagonale de l'exercice 2
(votre clone de la branche `ex02-js` ou `ex02-rust`, au choix).

Rappel des cercles de Clean Architecture (Martin, 2012), de l'intérieur vers l'extérieur :
**Entities** → **Use Cases** → **Interface Adapters** → **Frameworks & Drivers**.
Règle : les dépendances de code source ne pointent que vers l'intérieur.

## À faire

1. Pour chaque fichier, indiquez le cercle où il devrait vivre.
2. Repérez ce qui **ne rentre nulle part**… ou qui devrait être **coupé en deux**.

| JavaScript | Rust | Cercle ? | Remarque |
|---|---|---|---|
| `src/domain/rules.js` | `src/domain/model.rs` | | |
| `src/domain/ports.js` | `src/domain/ports.rs` | | |
| `src/domain/reserve-tickets.js` | `src/domain/reserve.rs` | | |
| `src/domain/pay-reservation.js` | `src/domain/pay.rs` | | |
| `src/adapters/http/routes.js` | `src/adapters/http.rs` | | |
| `src/adapters/sqlite/reservation-store.js` | `src/adapters/sqlite.rs` | | |
| `src/adapters/system/index.js` | `src/adapters/system.rs` | | |
| `src/adapters/memory/*` | `src/adapters/memory.rs`, `fakes.rs` | | |
| `src/main.js` | `src/main.rs` | | |
| Express, `node:sqlite` | axum, rusqlite | | |
