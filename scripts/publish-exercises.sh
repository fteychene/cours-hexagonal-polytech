#!/usr/bin/env bash
# Publie chaque exercice comme une branche autonome : la racine de la branche
# est le dossier de l'exercice, pour que les élèves puissent faire
#   git clone -b ex02-js --single-branch https://github.com/fteychene/cours-hexagonal-polytech.git
#
# Chaque publication ajoute un commit au-dessus du précédent (pas de force-push) :
# un élève qui a déjà cloné peut faire `git pull`. Si le dossier n'a pas changé,
# la branche n'est pas touchée.
#
# Usage : scripts/publish-exercises.sh [exercices|solutions|tout]
#   REMOTE (défaut origin), SOURCE (défaut HEAD), DRY_RUN=1 pour ne rien pousser.
set -euo pipefail

REMOTE=${REMOTE:-origin}
SOURCE=${SOURCE:-HEAD}
WHAT=${1:-exercices}

# dossier                                 branche
EXERCISES="
exercises/js/01-couches                   ex01-js
exercises/rust/ex01-couches               ex01-rust
exercises/js/02-hexagonal                 ex02-js
exercises/rust/ex02-hexagonal             ex02-rust
exercises/js/03-modele                    ex03-js
exercises/rust/ex03-modele                ex03-rust
exercises/04-clean                        ex04-clean
"
SOLUTIONS="
exercises/solutions/js/01-couches         ex01-js-solution
exercises/solutions/rust/ex01-couches     ex01-rust-solution
exercises/solutions/js/02-hexagonal       ex02-js-solution
exercises/solutions/rust/ex02-hexagonal   ex02-rust-solution
exercises/solutions/js/03-modele          ex03-js-solution
exercises/solutions/rust/ex03-modele      ex03-rust-solution
exercises/solutions/04-clean              ex04-clean-solution
"

case "$WHAT" in
  exercices) LIST=$EXERCISES ;;
  solutions) LIST=$SOLUTIONS ;;
  tout)      LIST="$EXERCISES$SOLUTIONS" ;;
  *) echo "usage: $0 [exercices|solutions|tout]" >&2; exit 2 ;;
esac

source_short=$(git rev-parse --short "$SOURCE")

publish() {
  local prefix=$1 branch=$2 tree parent="" commit
  tree=$(git rev-parse "$SOURCE:$prefix")

  if git ls-remote --exit-code --heads "$REMOTE" "$branch" >/dev/null 2>&1; then
    git fetch -q "$REMOTE" "+refs/heads/$branch:refs/remotes/$REMOTE/$branch"
    parent=$(git rev-parse "refs/remotes/$REMOTE/$branch")
    if [ "$(git rev-parse "$parent^{tree}")" = "$tree" ]; then
      echo "=  $branch (inchangée)"
      return
    fi
  fi

  commit=$(git commit-tree "$tree" ${parent:+-p "$parent"} \
    -m "$branch : $prefix @ $source_short")

  if [ -n "${DRY_RUN:-}" ]; then
    echo "~  $branch -> $commit (dry run)"
  else
    git push -q "$REMOTE" "$commit:refs/heads/$branch"
    echo "↑  $branch -> $(git rev-parse --short "$commit")"
  fi
}

# `[ -z ] && continue` plutôt que `[ -n ] && publish` : sur la dernière ligne vide
# de la liste, `[ -n "" ]` renverrait 1 comme statut de la boucle → échec du script.
while read -r prefix branch; do
  [ -z "$prefix" ] && continue
  publish "$prefix" "$branch"
done <<< "$LIST"
