# SRC05-04 — Notices et disclaimers : pages déclarées sans route (`P=113`/`114`/`115`)

Fiche fille de [SRC05](../../../ui-src05.md), issue de l’enquête SRC05
(28 décembre 2026, base `eef9dadb6af65e957d2b1f542e014eee8331f4d7`).

Les identifiants `P=113`/`114`/`115` ont des titulaires historiques
([C58](../C58.md) et [C68](../C68.md)), mais aucune fiche ne porte la
**route client** de ces pages : `ui_menu::Page::Notice` et
`Page::Disclaimer` existent, sont implémentées et ne sont jamais ouvertes.

## Contexte autonome

Dépôt Rust *Ice Age Village Reborn*, base à fixer par le coordinateur.
Références : `research/64-ui-panneaux.md` §3 (`P=113` empreinte « continuer »,
`P=114` notice `notice.content.notice`, `P=115` notice/disclaimer
`MessageDisclaimer_Text3`, `P=98`/`99` disclaimers), `research/65-ui-socle.md`
§2, `docs/progress/ui-src05.md` §9.

Comportement mesuré du client (base ci-dessus, lecture seule) :

- `ui_menu::Page` déclare sept variantes : `Guide`, `Credits`, `Contact`,
  `ContactAlternate`, `Policy`, `Notice`, `Disclaimer` ;
- `Page::content` sait rendre `Notice` (clé `.LANG` `notice.content.notice`)
  et `Disclaimer` (clé `.LANG` `MessageDisclaimer_Text3`) ;
- `main.rs` ne construit **jamais** `Page::Notice` ni `Page::Disclaimer`
  (0 occurrence) : aucun appelant de production, aucun raccourci, aucune
  fiche de `P=12` ne les atteint ;
- l’hôte unique est `Panel::Guide` (lecture), dont l’entrée par défaut est
  `Page::Guide` ;
- les identifiants `P=98`/`99`/`113`/`114`/`115` n’ont aucune route dans le
  client (`Panel` de `main.rs` l. 1370 : 12 variantes, aucune notice).

## Résultat demandé

1. Établir si ces pages sont atteignables dans l’original et par quelle
   entrée (clic de `P=12`, premier lancement, consentement) ; sans source
   décodée, laisser la conclusion **ouverte** et le consigner.
2. Si une route est établie, l’ajouter sans inventer de destination :
   réutiliser `Reading`/`Page` et le son décodé, avec retour vers
   l’appelant.
3. Sinon, retirer ou documenter les variantes mortes (`Page::Notice`,
   `Page::Disclaimer`) pour que la table des routes reste exacte.
4. Couvrir par un test « route déclarée ⇒ atteignable » ou par un test
   d’absence explicite.

## Périmètre et chemins réservés (à confirmer par le coordinateur)

- `crates/reborn-app/src/ui_menu.rs` (`Page`, `Reader`) — fiche active
  [EXT02](../../ui-ext02.md) déjà titulaire.
- `crates/reborn-app/src/main.rs` (entrée, `Panel`, pile) — intégrateur
  seulement.
- Aucun texte `.LANG`, aucune capture, aucun journal dans Git.

## Cas de recette obligatoires

| Cas | Chemin | État initial | Action | Attendu | Test |
|---|---|---|---|---|---|
| Route notice | à établir | profil neuf | action d’entrée | page notice lisible ou point ouvert consigné | test ou note |
| Route disclaimer | à établir | profil neuf | action d’entrée | page disclaimer lisible ou point ouvert consigné | test ou note |
| Cache absent | `notice.content.notice` absente | ouverture | — | état indisponible visible, jamais de silence | test unitaire |
| Retour | page ouverte | — | Échap | retour à l’appelant, `sfx_ui_back` | test de pile |
| Doublon | page déjà ouverte | — | réouverture | pile sans doublon | test `Reader` |

## Vérification et remise

- `bash tools/agent.sh env cargo test --locked -p reborn-app`
- `./dev build`, `./dev smoke` si `main.rs` change.
- `./dev agent check`, `python3 tools/infra/links.py`
- Note `docs/progress/<tache>.md` : base, chemins, symboles, tests, limites,
  prochaine vérification. Indexer par chemin, relire, `./dev guard`, puis
  `./dev agent finish`.
