# Corrigé — Exercice 3

- `src/domain/concert.js` porte maintenant les règles (6 billets, survente, prix dynamique) dans `Concert.reserve()`.
- `src/domain/reserve-tickets.js` ne fait plus qu'orchestrer : charger le concert et ses réservations, demander au modèle, sauver.
- `test/concert.test.js` : **aucun adapter, aucune horloge, aucun `async`**. On passe des valeurs, on vérifie une valeur.
  C'est déjà un pas vers le *Functional Core* de l'acte 8 : `Concert.reserve()` décide, il ne fait rien.

Discussion :
- Le use case est devenu presque trivial : c'est voulu.
- Où placer le prix dynamique si les règles tarifaires changent souvent ? Un objet `Tarification` à part se défend (Parnas : isoler ce qui change).
