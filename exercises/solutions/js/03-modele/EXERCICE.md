# Exercice 3 — Rendre la règle au modèle (~10 min)

On reprend le domaine de l'exercice 2 (sans HTTP ni SQLite : seuls le domaine et les adapters en mémoire restent).
`src/domain/concert.js` existe… mais il ne fait rien : toutes les règles sont dans `src/domain/reserve-tickets.js`.

```sh
npm test   # 4 tests verts au départ
```

## À faire

1. Déplacez la règle **« 6 billets max »** du use case (`reserve-tickets.js`) vers l'objet métier `Concert`.
   Les tests de `test/reserve-tickets.test.js` doivent rester verts.
2. Écrivez les tests de cette règle dans `test/concert.test.js`, directement sur `Concert`.
   **De quoi ces tests n'ont-ils plus besoin ?**
3. Si vous avez le temps : la survente et le prix dynamique peuvent-ils suivre le même chemin ?

## Pour la discussion

- Qu'est-ce que ça change pour quelqu'un qui lit le code pour la première fois ?
- Que reste-t-il dans le use case ?
