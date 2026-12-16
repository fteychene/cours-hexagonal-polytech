# Exercice 2 — L'horloge, c'est un port (~15 min)

La même billetterie, en hexagonale :

```
src/
├── domain/            ← le métier : aucun import d'axum ni de rusqlite
│   ├── model.rs
│   ├── ports.rs       ← les ports driven (traits)
│   ├── reserve.rs     ← port driving « réserver »
│   └── pay.rs         ← port driving « payer »
├── adapters/
│   ├── http.rs        ← driving : axum
│   ├── sqlite.rs      ← driven : stockage
│   ├── system.rs      ← driven : horloge système, paiement & mail (console)
│   ├── fakes.rs       ← fournis pour les tests
│   └── memory.rs      ← driven : pour les tests (À ÉCRIRE)
└── main.rs            ← configurateur
```

```sh
cargo run    # même API que l'exercice 1
cargo test
```

## À faire

1. Écrivez l'adapter de stockage **en mémoire** : `InMemoryStore` dans `src/adapters/memory.rs`
2. Écrivez une **horloge contrôlable** (qu'on peut faire avancer) : `ControllableClock` dans `src/adapters/memory.rs`
3. Dans `tests/expiration.rs`, testez qu'une réservation non payée **expire après 10 minutes** — sans attendre 10 minutes.

Bonus : testez qu'une réservation expirée **libère ses places**.

Faux paiement et fausses notifications sont fournis dans `src/adapters/fakes.rs`.
