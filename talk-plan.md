# Architecture hexagonale — support de cours

## Contexte (validé)

- **Type** : cours magistral théorique, ton « talk de conf » conservé (rituel d'ouverture, humour, punchlines, interpellation).
- **Public** : élèves ingénieurs info, 5e année. Savent développer en objet, notions de fonctionnel, ont tous fait un peu de Rust, connaissent l'archi controller/service/repository. Promo déjà eue en cours (slide bio conservée quand même).
- **Format** : 2 blocs de 1h30 → ~2h10 de contenu exposé + ~50 min de discussion/exercices. Élèves sur machine.
- **Découpage** : bloc 1 = hexagonale pure ; bloc 2 = la famille (DDD, Clean Architecture, Functional Core / Imperative Shell), puis une ouverture « pour aller plus loin » sur CQRS et Event Sourcing. La pause sert de transition.
- **Rythme** : ~1 slide/min, plus de schémas → **~130 slides** (~60 bloc 1, ~70 bloc 2).
- **Code** : exemples en **JavaScript pur** (non typé) et **Rust** (typé) — contraste contrat implicite vs. trait explicite.
- **Exercices** : code de départ (JS + Rust) et corrigés dans `exercises/` (voir `exercises/README.md`). Les slides de code sont alignées sur ce code ; en Rust, les ports sont passés en `&dyn Trait` et tout tient dans un crate par exercice. Chaque exercice est un projet autonome, publié sur sa propre branche (`ex01-js`, `ex01-rust`… `ex04-clean`, corrigés en `*-solution` publiés à la demande) par une GitHub Action ; chaque slide d'exercice montre la commande `git clone -b <branche> --single-branch https://github.com/fteychene/cours-hexagonal-polytech.git`.
- **Sources** : copies locales et liens dans `bibliographie/` (voir `bibliographie/README.md`).
- **Handle** : @fteychene (pas de logo).
- Hors périmètre (choix explicite) : Onion Architecture, Vertical Slice, clin d'œil au talk « Le design de l'erreur ».

## Fil rouge : billetterie de concert (simplifiée)

Règles métier :
- Une réservation bloque des places **10 min**, puis expire si elle n'est pas payée.
- **6 billets max** par commande.
- **Pas de survente** : capacité respectée par catégorie (fosse, gradin).
- **Prix dynamique** : majoration au-delà de 80 % de remplissage.

Ports :
- *Driving* (primaires) : API HTTP, CLI d'admin, tests automatisés.
- *Driven* (secondaires) : stockage (SQLite dans les exercices), prestataire de paiement, envoi de mail (simulés dans la console), **horloge** (clé pour tester l'expiration).
- Prix dynamique : **+20 %** à partir de 80 % de remplissage (valeur fixée dans le code des exercices).
- Port de stockage `ReservationStore` : `concertById`, `reservationsFor`, `reservationById`, `save`. Le store rend les réservations, c'est le domaine qui calcule les places restantes (donc l'expiration).

## Cadrage

**Question centrale** : *« L'architecture controller/service/repository, découpée par entités techniques, est-elle pertinente pour tous les projets ? »*

**Réponse défendue** : non. Dès qu'il y a du vrai métier, le découpage technique est le mauvais axe. « Entités techniques » couvre les deux sens : le découpage en packages par couche technique, et les entités ORM utilisées comme modèle métier.

---

## Bloc 1 — L'hexagonale pure (~60 min d'exposé, ~60 slides)

### Ouverture (~5 min)

- `[JOKE: ouverture, accrochée à un détail réel du moment — point d'accroche à choisir par François]`
- « Je vais essayer d'être intéressant pendant 3h. Bon, en vrai, on va surtout discuter, donc la moitié du boulot c'est vous. »
- Interpellation : « Levez la main ceux qui ont déjà écrit un `UserController`, un `UserService` et un `UserRepository`… Voilà. Gardez la main levée si votre `UserService` fait autre chose qu'appeler le repository. »
- Rassurance : « Vous inquiétez pas, on va pas jeter tout ce que vous avez appris. On va juste se demander *quand* ça marche. »
- Slide bio.
- Question centrale (ci-dessus), posée telle quelle.

### Acte 1 — Autopsie du controller/service/repository (~16 min)

On présente la billetterie écrite « comme d'habitude » : `ReservationController` → `ReservationService` → `ReservationRepository`, avec une entité ORM `Reservation` qui sert aussi de modèle métier.

- **Punchline** : *« Votre métier connaît votre base de données. »*
- Arguments :
  - Le découpage en couches regroupe le code selon les *étapes techniques* (HTTP, logique, SQL), pas selon les décisions susceptibles de changer — exactement la décomposition « conventionnelle » que Parnas critique. [Parnas 1972]
  - L'arborescence d'un projet devrait « crier » son domaine, pas son framework. Un projet en `controller/ service/ repository/` crie « Spring » (ou « Express »), pas « billetterie ». [Martin 2011, *Screaming Architecture*]
  - Cockburn lui-même : dans les schémas en couches, les gens ne prennent pas les « lignes » au sérieux, et la logique fuit d'une couche à l'autre. [Cockburn 2005]
  - L'entité ORM devient un sac de getters/setters, la logique part dans le service : modèle anémique. [Fowler 2003, *AnemicDomainModel*]
- Grille de lecture, posée juste avant l'exercice 1 (4 slides, ~4 min) :
  - Brooks sépare l'*essence* (les difficultés inhérentes au logiciel) des *accidents* (celles qui accompagnent sa production sans lui être inhérentes). Citation verbatim. [Brooks 1986]
  - Lemaire découpe en trois : complexité **essentielle** (le métier), **obligatoire** (la technique dont on ne peut pas se passer : HTTP, base, formats d'échange, réseau), **accidentelle** (ni le métier ni la technique ne l'exigent : la « dette technique »). [Lemaire 2018, d'après Brooks]
  - La billetterie rangée : essentielle = 6 billets, pas de survente, option 10 min, +20 % ; obligatoire = Express / axum, SQLite, JSON ; accidentelle = entité miroir de la table, règle dans un service qui parle à l'ORM, base à démarrer pour tester une règle.
  - Citation : « Une bonne conception cherche à minimiser la complexité accidentelle. » [Lemaire 2018]
  - Pas de lien explicite avec l'hexagone ici : on y revient à l'acte 3.
- `[ANECDOTE: optionnelle — un vrai projet où ce découpage a fait mal à François]`
- **Exercice 1 (sur machine, ~10 min)** : dans la version en couches,
  1. écrire un test de la règle « pas plus de 6 billets » **sans démarrer de base de données** ;
  2. lister ce qu'il faudrait toucher pour passer du stockage SQLite à une API de billetterie externe.
  
  Code : `exercises/js/01-couches`, `exercises/rust/ex01-couches` (branches `ex01-js` / `ex01-rust`).
  
  But : constater que la règle métier est inaccessible sans l'infra. Discussion collective. Au débrief, chaque fichier de la liste est classé essentielle / obligatoire / accidentelle.

### Acte 2 — L'intention de Cockburn (~10 min)

- Définition « marque de fabrique », lue d'un ton sec (Cockburn au lieu de Wikipedia) :
  > « Allow an application to equally be driven by users, programs, automated test or batch scripts, and to be developed and tested in isolation from its eventual run-time devices and databases. » — Alistair Cockburn, 2005 [Cockburn 2005]
- Dedans / dehors plutôt que haut / bas : l'asymétrie à exploiter est entre l'intérieur et l'extérieur de l'application ; le code de l'intérieur ne doit pas fuir vers l'extérieur. [Cockburn 2005]
- Pourquoi un hexagone ? « The hexagon is not a hexagon because the number six is important » — c'est juste pour avoir de la place pour dessiner des ports. [Cockburn 2005]
- Origine : nom « Ports and Adapters » (2005) ; formalisation récente dans un livre. [Cockburn & Garrido de Paz 2024]
- **Punchline** : *« Il n'y a pas de haut et de bas, il y a un dedans et un dehors. »*

### Acte 3 — Le vocabulaire : ports & adapters (~12 min)

- Port *driving* (primaire) : ce que le monde demande à l'application (`réserver`, `payer`).
- Port *driven* (secondaire) : ce dont l'application a besoin du monde (`stocker`, `encaisser`, `notifier`, `quelle heure est-il`).
- Adapter : traduit une techno vers un port (HTTP → `réserver`, SQLite ← `stocker`).
- Configurateur / composition root : l'endroit unique où on branche les adapters. [Cockburn & Garrido de Paz 2024]
- Code : un port en JS (contrat implicite, duck typing / fonction injectée) vs. un port en Rust (`trait`). On montre que le contrat existe dans les deux cas, mais que seul Rust le vérifie.
- Schéma : l'hexagone de la billetterie avec ses 3 ports driving et 4 ports driven.
- Retour sur les trois complexités de l'acte 1 : essentielle dans l'hexagone, obligatoire dans les adapters ; l'accidentelle existe toujours mais ne traverse plus la frontière. Présenté comme lecture du cours, pas comme citation.
- **Punchline** : *« Un port parle la langue du métier, pas celle de la techno. »* (`ReservationStore`, pas `SqliteReservationDao`.)

### Acte 4 — Le mécanisme : inversion de dépendance (~8 min)

- Schéma avant / après : la flèche de dépendance du service vers le repository s'inverse ; l'interface (le port) appartient au métier, l'adapter en dépend. [Martin 1996, DIP]
- En JS : rien ne l'impose, c'est une discipline (et un `import` mal placé suffit à la casser). En Rust : le module métier définit le trait. Dans les exercices (un seul crate) la frontière reste une convention vérifiable par `grep` ; avec un crate `domain` séparé, c'est le compilateur qui la garde.
- **Punchline** : *« Les dépendances pointent vers le métier. »*

### Acte 5 — Ce que ça achète (~10 min)

- Adapter en mémoire pour le stockage, horloge injectée : le cœur se teste en millisecondes, sans infra.
- Adapters interchangeables : HTTP aujourd'hui, CLI d'admin demain, même cœur. [Cockburn 2005 — l'intention « driven by users, programs, automated test or batch scripts »]
- Les tests sont un adapter driving comme un autre.
- **Punchline** : *« Le test est le premier client de votre application. »*
- **Exercice 2 (sur machine, ~15 min)** : écrire l'adapter de stockage en mémoire + une horloge contrôlable, puis tester l'expiration d'une réservation après 10 min sans attendre 10 min. En JS ou en Rust au choix. Code : `exercises/js/02-hexagonal`, `exercises/rust/ex02-hexagonal` (branches `ex02-js` / `ex02-rust`).
- **Ordre** : l'exercice 2 est posé **avant** les slides de code de l'acte 5 (adapters en mémoire, tests), qui servent de correction au débrief.

### Transition vers la pause

« L'hexagone vous dit où mettre la frontière. Il ne vous dit absolument pas quoi mettre dedans. C'est le sujet d'après la pause. »

---

## Bloc 2 — La famille (~70 min d'exposé, ~70 slides)

### Acte 6 — L'hexagone ne dit rien de l'intérieur → DDD (~20 min)

- Rappel express du bloc 1 (un schéma).
- L'hexagone est une architecture de *frontière* ; le DDD propose un modèle pour l'*intérieur*. Vernon présente explicitement l'hexagonale comme architecture d'accueil d'un modèle DDD. [Vernon 2013, chap. 4]
- Langage ubiquitaire : le code parle comme le métier (`Reservation.expire()`, `Catégorie.placesRestantes`). [Evans 2003]
- Entité métier ≠ entité ORM : retour sur « entités techniques » — l'entité JPA/ORM est façonnée par la table, l'entité métier par les règles. [Evans 2003] [Fowler 2003, *AnemicDomainModel*]
- On frôle les agrégats : la commande garantit « 6 billets max » et « pas de survente » comme invariants, sans entrer dans la théorie complète. [Evans 2003]
- **Punchline** : *« Le modèle est façonné par les règles, pas par les tables. »*
- **Exercice 3 (discussion / machine, ~10 min)** : déplacer la règle « 6 billets max » du use case vers l'objet métier `Concert` ; discuter de ce que ça change pour les tests et pour la lecture du code. Code : `exercises/js/03-modele`, `exercises/rust/ex03-modele` (branches `ex03-js` / `ex03-rust`).
- **Ordre** : l'exercice 3 est posé **avant** les slides `Concert.reserve()` / `Concert::reserve()`, qui servent de correction.

### Acte 7 — Clean Architecture (~15 min)

- Les cercles concentriques et la *dependency rule* : les dépendances de code source ne pointent que vers l'intérieur. [Martin 2012 ; Martin 2017]
- Même idée que l'hexagonale (Martin cite Hexagonal parmi ses inspirations dans le post de 2012), mais plus prescriptive : entities / use cases / interface adapters / frameworks & drivers. [Martin 2012]
- Schéma de correspondance : cercles de Martin ↔ hexagone de Cockburn.
- **Punchline** : *« Même règle, plus de cercles. »*
- **Exercice 4 (~10 min)** : placer chaque fichier de la billetterie hexagonale dans un cercle de Clean Architecture ; repérer ce qui ne rentre nulle part / ce qui se découpe en deux. Fiche : `exercises/04-clean/EXERCICE.md` (branche `ex04-clean`), sur le clone de l'exercice 2.

### Acte 8 — Functional Core, Imperative Shell (~15 min)

- Cœur fonctionnel : beaucoup de comportement, peu de dépendances. Coquille impérative : peu de comportement, beaucoup de dépendances. Les valeurs servent de frontière. [Bernhardt 2012]
- Le cœur ne *fait* pas les effets, il *renvoie des décisions sous forme de valeurs* (`Reserve { … }`, `Rejet(TropDeBillets)`) ; la coquille les exécute. En Rust : des enums. En JS : des objets littéraux.
- Lien avec l'hexagonale : on pousse les entrées-sorties encore plus loin vers l'extérieur ; certains ports driven disparaissent du cœur (l'horloge devient un paramètre `now`).
- Rendre les états illégaux non représentables : une `Reservation` expirée et une `Reservation` payée sont des types différents. [Minsky 2011] [Wlaschin 2018]
- **Punchline** : *« Rendre les états illégaux non représentables. »*

### Pour aller plus loin — cadrage (~1 min)

CQRS et Event Sourcing ne sont pas des architectures de frontière comme les précédentes : ce sont des patterns qui vivent *dans* ou *autour* du modèle. Greg Young : « CQRS is not a top-level architecture ». [Microsoft p&p 2012, Reference 2 ; Young 2010] Approche volontairement **naïve** : l'idée et son lien avec l'hexagone, pas les problèmes (cohérence éventuelle, versioning, infra) qui méritent un cours dédié. Code montré et commenté, **pas d'exercice**.

### Acte 9 — CQRS (~5 min)

- Point de départ : CQS — une méthode soit modifie l'état, soit renvoie une valeur, jamais les deux. [Meyer 1988]
- CQRS pousse l'idée au niveau du modèle : un modèle d'écriture (commandes, invariants métier) et un modèle de lecture (vues optimisées pour l'affichage). [Young 2010] [Fowler 2011]
- Dans l'hexagone : les ports driving se séparent en *commandes* (`réserver`, `payer`) qui traversent le domaine, et *requêtes* (`placesRestantes(concert)`) qui lisent une vue simple sans passer par les règles.
- Version naïve : même base, deux modèles. Code JS (deux modules) / Rust (deux traits `ReservationCommands` / `DisponibiliteQueries`).
- Fowler prévient : *« For some situations, this separation can be valuable, but beware that for most systems CQRS adds risky complexity. »* [Fowler 2011]
- **Punchline** : *« Écrire et lire ne sont pas le même métier. »*

### Acte 10 — Event Sourcing (~5 min)

- On ne stocke plus l'état, on stocke la suite des événements qui y ont mené ; l'état se recalcule. Exemple de Fowler : le gestionnaire de versions. [Fowler 2005]
- Billetterie : `ReservationCréée`, `ReservationPayée`, `ReservationExpirée`. Rust : un `enum` d'événements + un `fold` ; JS : un `reduce`.
- Lien avec FCIS : reconstruire l'état est une fonction pure ; lien avec l'hexagone : un port driven `EventStore` ; lien avec CQRS : les événements alimentent la vue des places restantes (projection).
- **Punchline** : *« L'état n'est qu'un résumé de l'historique. »*
- **Slide de mise en garde** : coût, versioning des événements (un événement publié ne se modifie plus), reconstruction des projections → « ça mérite un cours à part entière, ne le mettez pas partout ». [Young 2010] [Fowler 2005]

### Quand ne pas le faire (~3 min, 1–2 slides)

- CRUD pur, pas de règle métier, durée de vie courte : les couches techniques font très bien le job, l'hexagone ajoute de l'indirection pour rien.
- Slide citation : *« Often frameworks encourage you to have something like view-model-data as the top level namespaces; that's OK for smaller systems, but once any of these layers gets too big you should split your top level into domain oriented modules which are internally layered. »* [Fowler 2015]

### Clôture (~5 min)

- Rappel de la question d'ouverture : « Alors, controller/service/repository pour tous les projets ? Non. Dès qu'il y a du vrai métier, le découpage technique est le mauvais axe. »
- Conseils directs :
  - « À votre prochain projet, avant de créer le premier dossier, demandez-vous : où est le métier ? »
  - « Commencez par le cœur et ses tests, branchez la base après. »
  - « Ne cherchez pas l'hexagone parfait : cherchez la bonne frontière. »
  - « Et si c'est du CRUD, assumez-le, c'est très bien aussi. »
- Où retrouver les slides : @fteychene.
- « Je vous remercie beaucoup. »
- `[JOKE: sur le temps — avoir débordé / être presque à court]`
- « N'hésitez pas à venir discuter, c'est le moment. »

---

## Bibliographie (ordre de première citation)

1. **Parnas, D. L.** (1972). *On the Criteria To Be Used in Decomposing Systems into Modules*. Communications of the ACM, 15(12), 1053–1058. DOI : 10.1145/361598.361623. — ✅ vérifié
2. **Martin, R. C.** (2011). *Screaming Architecture*. https://blog.cleancoder.com/uncle-bob/2011/09/30/Screaming-Architecture.html — ✅ vérifié
3. **Cockburn, A.** (2005-09-04). *Hexagonal Architecture* (HaT Technical Report 2005.02). https://alistair.cockburn.us/hexagonal-architecture/ — ✅ vérifié (intention, citation « number six », dedans/dehors, critique des couches)
4. **Fowler, M.** (2003). *AnemicDomainModel*. https://martinfowler.com/bliki/AnemicDomainModel.html — ✅ vérifié (« one of those anti-patterns »)
5. **Cockburn, A. & Garrido de Paz, J. M.** (2024). *Hexagonal Architecture Explained*. ISBN 9781737519782 (édition mise à jour 2025 : ISBN 979-8-9985862-0-0). — ✅ vérifié (existence, contenu des chapitres)
6. **Martin, R. C.** (1996, juin). *The Dependency Inversion Principle*. C++ Report. https://cs.utexas.edu/~downing/papers/DIP-1996.pdf — ✅ vérifié (règles A et B)
7. **Vernon, V.** (2013). *Implementing Domain-Driven Design*, chap. 4 « Architecture », section « Hexagonal or Ports and Adapters ». Addison-Wesley. — ✅ section vérifiée
8. **Evans, E.** (2003). *Domain-Driven Design: Tackling Complexity in the Heart of Software*. Addison-Wesley. — référence canonique
9. **Martin, R. C.** (2012). *The Clean Architecture*. https://blog.cleancoder.com/uncle-bob/2012/08/13/the-clean-architecture.html — ✅ vérifié (« source code dependencies can only point inwards », cite Hexagonal et Onion)
10. **Martin, R. C.** (2017). *Clean Architecture: A Craftsman's Guide to Software Structure and Design*. Prentice Hall. — référence canonique
11. **Bernhardt, G.** (2012). *Boundaries* (talk, SCNA 2012) et screencast *Functional Core, Imperative Shell* (Destroy All Software). https://www.destroyallsoftware.com/talks/boundaries — ✅ vérifié
12. **Minsky, Y.** (2011-03-09). *Effective ML Revisited*. Jane Street Tech Blog. https://blog.janestreet.com/effective-ml-revisited/ — ✅ vérifié (date, section « Make illegal states unrepresentable »)
13. **Wlaschin, S.** (2018). *Domain Modeling Made Functional*. Pragmatic Bookshelf. — référence canonique
14. **Microsoft patterns & practices** (2012). *CQRS Journey — Reference 2: Introducing the Command Query Responsibility Segregation Pattern*. https://learn.microsoft.com/en-us/previous-versions/msp-n-p/jj591573(v=pandp.10) — ✅ contient « CQRS is not a top-level architecture » (échange Young / Dahan)
15. **Young, G.** (2010, novembre). *CQRS Documents*. https://cqrs.files.wordpress.com/2010/11/cqrs_documents.pdf — ✅ vérifié (la phrase « not a top-level architecture » vient de la réf. 14, pas de ce document)
16. **Meyer, B.** (1988). *Object-Oriented Software Construction*. Prentice Hall — origine de CQS. — référence canonique
17. **Fowler, M.** (2011-07-14). *CQRS*. https://martinfowler.com/bliki/CQRS.html — ✅ vérifié (citation exacte sur la « risky complexity »)
18. **Fowler, M.** (2005-12-12). *Event Sourcing*. https://martinfowler.com/eaaDev/EventSourcing.html — ✅ vérifié
19. **Fowler, M.** (2015-08-26). *PresentationDomainDataLayering*. https://martinfowler.com/bliki/PresentationDomainDataLayering.html — ✅ vérifié (citation de « Quand ne pas le faire »)
20. **Brooks, F. P., Jr.** (1986). *No Silver Bullet: Essence and Accident in Software Engineering*. Proceedings of the IFIP Tenth World Computing Conference ; repris dans IEEE Computer 20(4), 1987. Acte 1. — ✅ citation « Following Aristotle, I divide them into essence… » vérifiée
21. **Lemaire, A.** (2018-02-08). *Dette technique et entropie du logiciel* (talk, Swcrafters Rennes & Nantes, JUG Tours). Slides : https://speakerdeck.com/lilobase/dette-technique-et-entropie-du-logiciel-swcrafters-rennes-and-nantes-jug-tours — vidéo : https://www.youtube.com/watch?v=VKe9EE4MUxk. Actes 1, 3. — ✅ triade et « Une bonne conception cherche à minimiser la complexité accidentelle » vérifiées dans les slides ; attribution de la triade à Lemaire confirmée par Onepoint (« basés sur la conception d'A. Lemaire »). Billet d'origine (lilobase.me, « Certaines complexités sont plus utiles que d'autres ») en 404.

Réf. 20–21 ajoutées après coup : numérotation non réordonnée.

Copies locales et statut détaillé : `bibliographie/README.md`.

## Placeholders ouverts

- `[JOKE: ouverture]` — point d'accroche réel à choisir.
- `[JOKE: temps]` — clôture.
- `[ANECDOTE: projet en couches qui a fait mal]` — optionnelle, acte 1.
