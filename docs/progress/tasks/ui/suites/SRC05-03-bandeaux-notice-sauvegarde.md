# SRC05-03 — Bandeaux `notice` et flash de sauvegarde

Fiche fille de [SRC05](../../../ui-src05.md), issue de l’enquête SRC05
(28 décembre 2026, base `eef9dadb6af65e957d2b1f542e014eee8331f4d7`). Aucun
titulaire : ces deux bandeaux n’ont pas d’identifiant `P` et ne relèvent ni
de C59 (popups `17/40/49/55/79`) ni de C56 (écrans `1/39/42/53/62`).

## Contexte autonome

Dépôt Rust *Ice Age Village Reborn*, base à fixer par le coordinateur.
Références : `research/65-ui-socle.md` §2 (ligne « Notices, sauvegarde,
F2 debug : aucun test dédié, hors 1:1 »), `research/64-ui-panneaux.md`
(`P=40`/`49`/`79` popups OK, `P=17` alertes), `docs/progress/ui-src05.md`
§5 #21–22, §7 P7–P8, §8.

Comportement mesuré du client (base ci-dessus, lecture seule) :

- `main.rs` l. 5939–5952 : un bandeau unique `notice` s’affiche à 62 % de la
  hauteur, en jaune, pendant 2,5 à 3 s ; il est masqué dès qu’une complétion
  ou un dialogue de quête est ouvert ;
- les textes viennent de deux origines mêlées : `.LANG` pour certaines
  raisons (`ui_quests::lock_reason`, `MessageBreedingMenu_NoFamilies`,
  `ui_shop::unavailable_label`, `MessageCoppa_Confirm`) et **littéraux
  français en dur** pour d’autres :
  - `main.rs` l. 1933 : `Placement impossible` (refus de pose d’objet) ;
  - `main.rs` l. 4005 : refus de soumission de nom (passe par
    `unavailable_label`, donc localisé) ;
  - `main.rs` l. 5953–5962 : flash de sauvegarde `Sauvegarde OK` /
    `Echec sauvegarde` (affiche deux lignes en dur, couleur différente) ;
- le bandeau de montée de niveau (`main.rs` l. 3837) retombe sur
  `NIVEAU {n} !` quand la table ne fournit rien (couvert par
  [EXT06](../../ui-ext06.md), à ne pas dupliquer ici).

## Résultat demandé

1. Localiser les deux littéraux du bandeau (`Placement impossible`) et du
   flash de sauvegarde via des clés `.LANG` existantes ou un repli
   `MessageQuestionMark`.
2. Éviter la collision d’affichage : un seul bandeau à la fois, priorité
   définie, durée constante, masquage sur ouverture d’une modale.
3. Ajouter des tests de libellé (aucun littéral, aucun marqueur `[...]`) et
   de priorité d’affichage.
4. Si une clé `.LANG` manque, laisser le point ouvert et le consigner : ne
   pas inventer de texte.

## Périmètre et chemins réservés (à confirmer par le coordinateur)

- `crates/reborn-app/src/main.rs` (bandeau, flash) — intégrateur seulement.
- Un module dédié peut être proposé si le coordinateur préfère isoler
  l’affichage (`ui_reborn.rs` est déjà pris par
  [EXT12](../../ui-ext12.md)).
- Aucun texte `.LANG` en clair, aucun profil, aucune capture dans Git.

## Cas de recette obligatoires

| Cas | Chemin | État initial | Action | Attendu | Test |
|---|---|---|---|---|---|
| Refus de pose | village, objet en stock | place impossible | cliquer pour poser | bandeau localisé, jamais de littéral | test unitaire |
| Sauvegarde OK | session | écriture réussie | action | flash localisé, durée constante | test unitaire |
| Sauvegarde en échec | profil en lecture seule | écriture refusée | action | flash d’échec distinct, aucun succès affiché | test unitaire |
| Priorité modale | complétion ouverte | — | déclencher un bandeau | le bandeau est masqué | test unitaire |
| Quête verrouillée | GOALS | quête non débloquée | Entrée | bandeau `lock_reason` inchangé | test existant |
| Langue longue | locale longue | — | déclencher | texte non tronqué, pas de clé brute | test de libellé |

## Vérification et remise

- `bash tools/agent.sh env cargo test --locked -p reborn-app`
- `./dev build`, `./dev smoke` puis scénario ciblé sur profil temporaire.
- `./dev agent check`, `python3 tools/infra/links.py`
- Note `docs/progress/<tache>.md` : base, chemins, symboles, signatures,
  tests, limites, prochaine vérification. Indexer par chemin, relire,
  `./dev guard`, puis `./dev agent finish`.
