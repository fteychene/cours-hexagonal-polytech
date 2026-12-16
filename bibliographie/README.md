# Bibliographie — Architecture hexagonale

Toutes les références du cours, dans l'ordre de première citation (même numérotation que `talk-plan.md`).
Les copies des textes publics sont dans `documents/` (récupérées le 2026-11-24).

> **Usage des copies** : elles servent à préparer le cours et à le donner hors ligne.
> Les droits restent à leurs auteurs. Pour les élèves, donnez **les liens**, pas les fichiers.

Légende : 📄 copie locale · 🔗 lien seulement (vidéo) · 📚 livre (non téléchargeable) · ✅ citation vérifiée dans le texte

---

## Bloc 1 — L'hexagonale

| # | Référence | Cité dans | Copie |
|---|---|---|---|
| 1 | **Parnas, D. L.** (1972). *On the Criteria To Be Used in Decomposing Systems into Modules*. Communications of the ACM, 15(12), 1053–1058. doi:[10.1145/361598.361623](https://doi.org/10.1145/361598.361623) | Acte 1 | 📄 `01-parnas-1972-criteria-decomposing-modules.pdf` (copie universitaire, TU Eindhoven) |
| 2 | **Martin, R. C.** (2011-09-30). *Screaming Architecture*. https://blog.cleancoder.com/uncle-bob/2011/09/30/Screaming-Architecture.html | Acte 1 | 📄 `02-martin-2011-screaming-architecture.pdf` |
| 3 | **Cockburn, A.** (2005-09-04). *Hexagonal Architecture* (HaT Technical Report 2005.02). https://alistair.cockburn.us/hexagonal-architecture/ | Actes 1, 2, 5 | 📄 `03-cockburn-2005-hexagonal-architecture.pdf` — ✅ intention, « number six », dedans/dehors, critique des couches |
| 4 | **Fowler, M.** (2003). *AnemicDomainModel*. https://martinfowler.com/bliki/AnemicDomainModel.html | Actes 1, 6 | 📄 `04-fowler-2003-anemic-domain-model.pdf` — ✅ « This is one of those anti-patterns… » |
| 5 | **Cockburn, A. & Garrido de Paz, J. M.** (2024). *Hexagonal Architecture Explained*. Humans and Technology Press. ISBN 978-1-7375197-8-2 (éd. mise à jour 2025 : ISBN 979-8-9985862-0-0) | Actes 2, 3 | 📚 livre — mais l'extrait de **code** du livre est publié par l'auteur : 📄 `05b-cockburn-hexarch-book-code-v0.9a.pdf` ([source](https://alistaircockburn.com/code%20hexarch%20book%20v0.9a.pdf)) |
| 6 | **Martin, R. C.** (1996, juin). *The Dependency Inversion Principle*. C++ Report (« Engineering Notebook »). | Acte 4 | 📄 `06-martin-1996-dependency-inversion-principle.pdf` ([copie UT Austin](https://cs.utexas.edu/~downing/papers/DIP-1996.pdf)) — ✅ les deux règles A et B |

## Bloc 2 — La famille

| # | Référence | Cité dans | Copie |
|---|---|---|---|
| 7 | **Vernon, V.** (2013). *Implementing Domain-Driven Design*, chap. 4 « Architecture », section « Hexagonal or Ports and Adapters ». Addison-Wesley. | Acte 6 | 📚 |
| 8 | **Evans, E.** (2003). *Domain-Driven Design: Tackling Complexity in the Heart of Software*. Addison-Wesley. | Acte 6 | 📚 |
| 9 | **Martin, R. C.** (2012-08-13). *The Clean Architecture*. https://blog.cleancoder.com/uncle-bob/2012/08/13/the-clean-architecture.html | Acte 7 | 📄 `09-martin-2012-the-clean-architecture.pdf` — ✅ « This rule says that source code dependencies can only point inwards. » ; cite bien Hexagonal et Onion |
| 10 | **Martin, R. C.** (2017). *Clean Architecture: A Craftsman's Guide to Software Structure and Design*. Prentice Hall. | Acte 7, corrigé ex. 4 | 📚 |
| 11 | **Bernhardt, G.** (2012). *Boundaries* (talk, SCNA 2012) et screencast *Functional Core, Imperative Shell* (Destroy All Software). https://www.destroyallsoftware.com/talks/boundaries | Acte 8 | 🔗 vidéo, à regarder en ligne |
| 12 | **Minsky, Y.** (2011-03-09). *Effective ML Revisited*. Jane Street Tech Blog. https://blog.janestreet.com/effective-ml-revisited/ | Acte 8 | 📄 `12-minsky-2011-effective-ml-revisited.pdf` — ✅ date ; + 📄 `12b-minsky-effective-ml-slides-cornell-2013.pdf` (slides du talk, liste « make illegal states unrepresentable ») |
| 13 | **Wlaschin, S.** (2018). *Domain Modeling Made Functional*. Pragmatic Bookshelf. | Acte 8 | 📚 |

## Ajouts — Les trois complexités (acte 1)

| # | Référence | Cité dans | Copie |
|---|---|---|---|
| 20 | **Brooks, F. P., Jr.** (1986). *No Silver Bullet: Essence and Accident in Software Engineering*. IFIP 1986 ; repris dans IEEE Computer 20(4), 1987. | Acte 1 | 📄 `20-brooks-1986-no-silver-bullet.pdf` ([copie worrydream.com](https://worrydream.com/refs/Brooks-NoSilverBullet.pdf)) — ✅ « Following Aristotle, I divide them into essence—the difficulties inherent in the nature of the software—and accidents—those difficulties that today attend its production but that are not inherent. » |
| 21 | **Lemaire, A.** (2018-02-08). *Dette technique et entropie du logiciel* (Swcrafters Rennes & Nantes, JUG Tours). [Slides](https://speakerdeck.com/lilobase/dette-technique-et-entropie-du-logiciel-swcrafters-rennes-and-nantes-jug-tours) · [vidéo](https://www.youtube.com/watch?v=VKe9EE4MUxk) | Actes 1, 3 | 📄 `21-lemaire-2018-dette-technique-entropie-logiciel.pdf` — ✅ « La complexité d'un logiciel dépend de trois facteurs » (accidentelle, obligatoire, essentielle) ; « Une bonne conception cherche à minimiser la complexité accidentelle » |

Attribution de la triade à Lemaire : confirmée par [Onepoint, « Dette technique et Entropie des Systèmes »](https://www.groupeonepoint.com/fr/publications/dette-technique-et-entropie-des-systemes/) (« basés sur la conception d'A. Lemaire ») et [Berteau 2022](https://amaelberteau.com/software-engineering/complexite-accidentelle-croissance-entreprise), qui cite le billet de Lemaire « Certaines complexités sont plus utiles que d'autres » (lilobase.me, aujourd'hui en 404). Le lien triade → hexagonale est fait par Julien Topçu ([slides](https://slides.com/julientopcu/architecture-hexagonale-un-pattern-de-gestion-de-la-complexit-logicielle-et-de-la-dette-technique), non daté) — non cité dans le cours.

## Pour aller plus loin — CQRS & Event Sourcing

| # | Référence | Cité dans | Copie |
|---|---|---|---|
| 14 | **Microsoft patterns & practices** (2012). *CQRS Journey — Reference 2: Introducing the Command Query Responsibility Segregation Pattern*. https://learn.microsoft.com/en-us/previous-versions/msp-n-p/jj591573(v=pandp.10) | Cadrage | 📄 `14-microsoft-2012-cqrs-journey-reference-2.pdf` — ✅ « Greg Young: I would absolutely agree with that statement. CQRS is not a top-level architecture. » |
| 15 | **Young, G.** (2010, novembre). *CQRS Documents*. https://cqrs.files.wordpress.com/2010/11/cqrs_documents.pdf | Actes 9, 10 | 📄 `15-young-2010-cqrs-documents.pdf` (56 p.) |
| 16 | **Meyer, B.** (1988). *Object-Oriented Software Construction*. Prentice Hall. | Acte 9 | 📚 |
| 17 | **Fowler, M.** (2011-07-14). *CQRS*. https://martinfowler.com/bliki/CQRS.html | Acte 9 | 📄 `17-fowler-2011-cqrs.pdf` — ✅ « For some situations, this separation can be valuable, but beware that for most systems CQRS adds risky complexity. » |
| 18 | **Fowler, M.** (2005-12-12). *Event Sourcing*. https://martinfowler.com/eaaDev/EventSourcing.html | Acte 10 | 📄 `18-fowler-2005-event-sourcing.pdf` |
| 19 | **Fowler, M.** (2015-08-26). *PresentationDomainDataLayering*. https://martinfowler.com/bliki/PresentationDomainDataLayering.html | « Quand ne pas le faire » | 📄 `19-fowler-2015-presentation-domain-data-layering.pdf` — ✅ voir citation ci-dessous |

### Citation trouvée pour « Quand ne pas le faire » (Fowler, 2015)

> « Often frameworks encourage you to have something like view-model-data as the top level namespaces; that's OK for smaller systems, but once any of these layers gets too big you should split your top level into domain oriented modules which are internally layered. »

Et, juste avant :

> « Although presentation-domain-data separation is a common approach, it should only be applied at a relatively small granularity. »

---

## Ce qui reste invérifiable en ligne

- **Livres** (5, 7, 8, 10, 13, 16) : pas de copie publique ; les citations du cours qui s'y réfèrent sont des paraphrases.
- **Young 2010** : le document ne contient pas lui-même la phrase « not a top-level architecture » — elle vient de l'échange Young / Dahan cité par Microsoft (réf. 14), et c'est bien ce que le slide attribue.
