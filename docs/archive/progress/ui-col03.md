# COL03 — Vignettes des membres

Remise du 28 décembre 2026, base `bdc80975bfdcb7a7863b254fca6d4e08b3fec800`,
branche `agent/ui-lot-shop-hud-2`, worktree `ui-lot-shop-hud-2`.
Écriture limitée à `crates/reborn-app/src/ui_shop.rs` et à cette note.
Travail sans Ghidra, sans capture, sans cache ; tests synthétiques.
La galerie garde sa propre source (`CollectionLog` / `21_012` +
`IceAgeCollections`) : le dossier P30 (nurserie/éclosion, `research/74`) ne
valide aucun élément de cette vue.

## Décisions

1. **État de découverte corrigé** — la carte d'un emplacement n'avait que deux
   états (`states[slot] == SLOT_COMPLETE_STATE` → coche, sinon cadenas). Un
   emplacement déjà découvert mais incomplet (stade `1..3` d'un animal
   évolutif, `research/14` : « valeur `obj + 0xec` ») affichait donc un
   cadenas, comme un emplacement vide. `collection_member_state` distingue
   désormais `Missing` (`0` ou sauvegarde absente), `Discovered` (valeur
   positive ≠ `4`) et `Complete` (`4`, `SLOT_COMPLETE_STATE`) ; `draw_collections`
   n'affiche la coche que pour `Complete` et le cadenas que pour `Missing`.
   Provenance : `reborn-formats/src/collections.rs` (`SLOT_COMPLETE_STATE`),
   `reborn-core/src/collections.rs` (`on_event`), `research/14-collections.md` ;
   confiance élevée sur la donnée et la règle. Le **marqueur visuel** d'un
   emplacement intermédiaire reste inconnu (aucune source de dessin dans
   `research/14` ni `research/31`) : il est laissé sans coche ni cadenas plutôt
   que d'inventer un symbole.
2. **Appariement membre ↔ état explicite** — `collection_member_cards` apparie
   chaque emplacement de `CollectionDef::animals` (maximum 4) à l'état de
   découverte du **même index** ; la boucle de dessin itère ce résultat au lieu
   de recalculer l'état à partir de l'index de la carte. Un emplacement hors
   bornes ou une sauvegarde absente valent `Missing`.
3. **Aucune valeur de jeu codée** — les états viennent du cœur
   (`CollectionLog::slot_states`), les libellés de `element_label` (`.LANG` +
   catalogue, repli localisé `MessageQuestionMark`, jamais l'identifiant brut).
   Aucun branchement `main.rs`.

## Constats et mesures

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| 1 | Collection à 3 membres (`deco_alpha`, `deco_beta`, `ani_inconnu`), aucune sauvegarde | `draw_collections` (Collections) | `collection_member_cards`, `collection_member_state` | `21_012` + `CollectionLog::slot_states` | 3 cartes, aucune coche | 3 cartes `[0, 1, 2]`, chacune `Missing` | Élevée (test) |
| 2 | Deux membres proches (`deco_alpha` / `deco_beta`) | idem | `element_label` | `.LANG` + `Catalog` | Libellés distincts, jamais l'identifiant | `Souche` / `Souche longue` | Élevée (test) |
| 3 | Membre inconnu du catalogue (`ani_inconnu`) | idem | `element_label` → `missing_name_label` | `.LANG` `MessageQuestionMark` | Repli localisé générique | `?` | Élevée (test) |
| 4 | Événement stade 2 sur `deco_alpha` | `CollectionLog::on_event` | `collection_member_state` | `IceAgeCollections` (`[2, 0, 0, 0]`) | Carte 0 découverte, sans cadenas | `Discovered` pour 0, `Missing` pour 1 et 2 | Élevée (test) |
| 5 | Stade 1 sur `deco_beta` | idem | idem | `[2, 1, 0, 0]` | Même état de découverte, index distincts | `Discovered`, `Discovered`, `Missing` | Élevée (test) |
| 6 | Complétion des deux membres (`template_flag ≠ 0` → `4`) | idem | idem | `[4, 4, 0, 0]` | Coches sur 0 et 1, cadenas sur 2 | `Complete`, `Complete`, `Missing` | Élevée (test) |
| 7 | Index 4 / sauvegarde absente | idem | `collection_member_state` | — | Aucun état inventé | `Missing` dans les deux cas | Élevée (test) |

## Fichiers modifiés

- `crates/reborn-app/src/ui_shop.rs` : `CollectionMemberState`,
  `collection_member_state`, `collection_member_cards`, boucle de cartes de la
  branche Collections de `draw_collections`, helper de test
  `collection_slot_table`, test
  `collection_member_cards_bind_each_slot_to_its_own_member_and_discovery_state`.
- `docs/progress/ui-col03.md` : cette note.

## Commandes réellement exécutées

- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_shop::tests::collection_member_cards`
  → `1 passed; 0 failed`.
- Vérifications de remise (`cargo test --locked -p reborn-app`, `./dev agent check`,
  `./dev agent finish`) : voir la note de lot et la remise finale.

## Limites

- **Alignement des emplacements non contigus** : `parse_collections` retire
  les noms vides et compacte `animals`, alors que la sauvegarde garde quatre
  états positionnels. Une collection dont l'emplacement 1 est vide verrait donc
  l'état de l'emplacement 2 appliqué au membre décalé. Le défaut est dans
  `reborn-formats`/`reborn-core` (hors périmètre et hors fichier autorisé) :
  `ui_shop.rs` ne peut pas restaurer la position d'origine depuis
  `CollectionDef`. Signalé comme question ouverte (propriétaire :
  `reborn-formats`/`reborn-core`, fiche SRC06 §5 B6).
- Aucun rendu pixel : les assertions portent sur les données appariées et les
  libellés ; `draw_check`/`draw_lock` exigent un contexte Macroquad.
- Le marqueur visuel d'un membre découvert mais incomplet n'est pas démontré
  (source absente) : son absence est une convention du client.
- La table de test est synthétique et ne reflète aucune donnée propriétaire.

## Branchement `main.rs`

Aucun requis : `draw_collections` garde sa signature ; seuls l'état affiché par
carte et l'appariement membre/état changent. Le site d'appel
`main.rs` (`Panel::Collections`) reste inchangé.

## Prochain contrôle

COL04 (progression et remise) réutilise `collection_member_cards` et les états
du cœur ; vérifier à l'écran, dans un profil isolé avec cache local, une
collection à quatre emplacements dont un seul est à un stade intermédiaire.
