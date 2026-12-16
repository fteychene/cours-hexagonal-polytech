# Corrigé — Exercice 4

| JavaScript | Rust | Cercle | Remarque |
|---|---|---|---|
| `src/domain/rules.js` | `src/domain/model.rs` | **Entities** | Constantes et règles métier pures (`isActiveAt`). |
| `src/domain/ports.js` | `src/domain/ports.rs` | **Use Cases** | Chez Martin, les interfaces dont les use cases ont besoin (*gateways*) sont déclarées côté use cases. |
| `src/domain/reserve-tickets.js` | `src/domain/reserve.rs` | **Use Cases**… **à couper en deux** | « 6 billets max », « pas de survente », « prix dynamique » sont des règles d'*entreprise* → Entities. L'orchestration (charger, sauver) reste un use case. C'est exactement l'exercice 3. |
| `src/domain/pay-reservation.js` | `src/domain/pay.rs` | **Use Cases** (même remarque) | « On ne paie pas une réservation expirée » est une règle d'entité. |
| `src/adapters/http/routes.js` | `src/adapters/http.rs` | **Interface Adapters** | Controller **et** presenter à la fois (traduction des erreurs en codes HTTP, DTO en Rust). Clean les séparerait. |
| `src/adapters/sqlite/reservation-store.js` | `src/adapters/sqlite.rs` | **Interface Adapters** | Gateway : traduit lignes ↔ objets métier. |
| `src/adapters/system/index.js` | `src/adapters/system.rs` | **Interface Adapters** | Horloge, paiement, mail. Un vrai client de paiement serait ici, sa lib HTTP dans le cercle externe. |
| `src/adapters/memory/*` | `src/adapters/memory.rs`, `fakes.rs` | **Interface Adapters** | Des adapters comme les autres, utilisés par les tests. |
| `src/main.js` | `src/main.rs` | **Ne rentre nulle part** proprement | C'est le configurateur : il dépend de tout. Dans son livre (2017), Martin le place à l'extérieur, comme le composant le plus « sale » du système. |
| Express, `node:sqlite` | axum, rusqlite | **Frameworks & Drivers** | Le code qu'on n'écrit pas. |

À faire ressortir :
- L'hexagone dit « dedans / dehors ». Clean découpe le dedans en deux (Entities / Use Cases) et le dehors en deux (Adapters / Frameworks).
- Le seul vrai désaccord de rangement, c'est le mélange règles d'entreprise / règles d'application dans les use cases : Clean vous force à le voir.
