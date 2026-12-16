# Exercice 2 — L'horloge, c'est un port (~15 min)

La même billetterie, en hexagonale :

```
src/
├── domain/                 ← le métier : aucun import d'infra
│   ├── ports.js            ← contrats des ports driven (JSDoc)
│   ├── rules.js
│   ├── reserve-tickets.js  ← port driving « réserver »
│   └── pay-reservation.js  ← port driving « payer »
├── adapters/
│   ├── http/               ← driving : Express
│   ├── sqlite/             ← driven : stockage
│   ├── system/             ← driven : horloge système, paiement & mail (console)
│   └── memory/             ← driven : pour les tests (À ÉCRIRE)
└── main.js                 ← configurateur
```

```sh
npm install # une fois
npm start   # même API que l'exercice 1
npm test
```

## À faire

1. Écrivez l'adapter de stockage **en mémoire** : `src/adapters/memory/reservation-store.js`
2. Écrivez une **horloge contrôlable** (qu'on peut faire avancer) : `src/adapters/memory/clock.js`
3. Dans `test/expiration.test.js`, testez qu'une réservation non payée **expire après 10 minutes** — sans attendre 10 minutes.

Bonus : testez qu'une réservation expirée **libère ses places**.

Faux paiement et fausses notifications sont fournis dans `src/adapters/memory/fakes.js`.
