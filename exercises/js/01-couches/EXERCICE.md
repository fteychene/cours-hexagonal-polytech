# Exercice 1 — Ça fait mal où ? (~10 min)

La billetterie, écrite « comme d'habitude » : `controllers/`, `services/`, `models/` (entités façon ORM sur SQLite).

```sh
npm install           # une fois
npm start    # http://localhost:3000 (PORT=xxxx pour changer de port)
curl -X POST localhost:3000/concerts/c1/reservations \
  -H 'content-type: application/json' -H 'x-buyer-id: alice' \
  -d '{"category":"fosse","quantity":2}'
```

## À faire

1. Dans `test/reserve.test.js`, écrivez un test de la règle **« pas plus de 6 billets »** **sans démarrer de base de données**. (`npm test`)
2. Listez **tout ce qu'il faudrait toucher** pour passer du stockage SQLite à une **API de billetterie externe** (un service HTTP qui gère les places à notre place).

## Pour le débrief

- Avez-vous réussi le test sans base ? Comment ?
- Combien de fichiers dans votre liste ? Combien d'entre eux contiennent une règle métier ?
