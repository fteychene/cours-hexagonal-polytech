# Exercices — Architecture hexagonale

Code de départ des 4 exercices du cours, en **JavaScript** (non typé) et en **Rust** (typé).
Fil rouge : une billetterie de concert (simplifiée).

| # | Slide | Durée | JavaScript | Rust | Branche (JS / Rust) |
|---|---|---|---|---|---|
| 1 | Ça fait mal où ? (version en couches) | ~10 min | `js/01-couches` | `rust/ex01-couches` | `ex01-js` / `ex01-rust` |
| 2 | L'horloge, c'est un port | ~15 min | `js/02-hexagonal` | `rust/ex02-hexagonal` | `ex02-js` / `ex02-rust` |
| 3 | Rendre la règle au modèle | ~10 min | `js/03-modele` | `rust/ex03-modele` | `ex03-js` / `ex03-rust` |
| 4 | Ranger la billetterie dans les cercles | ~10 min | `04-clean/EXERCICE.md` (pas de code) | | `ex04-clean` |

Chaque dossier est un projet **autonome** (son propre `package.json` ou `Cargo.toml`) et contient son `EXERCICE.md`.

## Récupérer un exercice (élèves)

Chaque exercice est publié sur sa propre branche, dont la racine est le dossier de l'exercice :

```sh
git clone -b ex02-js --single-branch https://github.com/fteychene/cours-hexagonal-polytech.git
```

`--single-branch` évite de récupérer les autres exercices… et les corrigés.

## Publication des branches (enseignant)

L'action `.github/workflows/publish-exercises.yml` appelle `scripts/publish-exercises.sh` :

- à chaque push sur `main` qui touche `exercises/` : branches `exNN-js`, `exNN-rust`, `ex04-clean` ;
- à la main (Actions → *Publier les exercices* → `solutions` ou `tout`) : branches `*-solution`.

Chaque publication ajoute un commit au-dessus du précédent (pas de force-push) : `git pull` suffit côté élève.
Une branche dont le dossier n'a pas changé n'est pas touchée. En local : `DRY_RUN=1 scripts/publish-exercises.sh tout`.


## Règles métier

- Une réservation bloque des places **10 minutes**, puis expire si elle n'est pas payée.
- **6 billets max** par commande.
- **Pas de survente** : capacité respectée par catégorie (`fosse`, `gradin`).
- **Prix dynamique** : +20 % à partir de 80 % de remplissage.

## Prérequis

- **JavaScript** : Node.js **≥ 22.13** (utilise `node:sqlite`, intégré à Node : pas de module natif à compiler).
  ```sh
  cd js/02-hexagonal   # ou la racine de votre clone
  npm install
  npm test
  npm start            # ex. 1 et 2 — API sur http://localhost:3000 (PORT=xxxx pour changer)
  ```
- **Rust** : toolchain stable récente (édition 2024). Le premier build compile SQLite (`rusqlite`, feature `bundled`) et axum : **lancez-le avant le cours** (une fois par exercice : chaque projet a son propre `target/`).
  ```sh
  cd rust/ex02-hexagonal   # ou la racine de votre clone
  cargo build
  cargo test
  cargo run                # ex. 1 et 2 — API sur http://localhost:3000 (PORT=xxxx pour changer)
  ```

## API (exercices 1 et 2)

```sh
curl -X POST localhost:3000/concerts/c1/reservations \
  -H 'content-type: application/json' -H 'x-buyer-id: alice' \
  -d '{"category":"fosse","quantity":2}'

curl -X POST localhost:3000/reservations/<id>/payment
```

## État de départ

- Ex 1 et 2 : les tests à écrire sont marqués `test.todo` (JS) ou `#[ignore]` (Rust) : la suite passe, rien n'est encore testé.
- Ex 3 : 4 tests verts au départ, qui doivent rester verts après le refactoring.

## Corrigés

Dans `solutions/` (à distribuer après chaque exercice, via les branches `*-solution`) : `solutions/js`, `solutions/rust`, `solutions/04-clean/CORRIGE.md`,
et un `CORRIGE.md` par exercice pour le débrief.
