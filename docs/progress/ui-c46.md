# C46 — Nurserie et incubation

Branche `agent/ui-c46`, base `178e0a921b163b1c81ada61d50e907ec5268051a` (main
propre, à jour). Prérequis C37 (`f41e221`, composants/typographie) vérifié
ancêtre de `HEAD` ; C36/C38/C39/C40/C43 et les modules C72-01/C72-02 sont
présents sur la base. Aucun autre worktree modifié, aucun cache local ni
profil écrit, aucun contenu propriétaire dans Git.

## Périmètre livré

- `crates/reborn-app/src/ui_nursery.rs` : modèles purs et dessin ajusté,
  8 tests neufs (13 tests `ui_nursery` au total).
- `docs/progress/ui-c46.md` : cette note.

Aucun autre fichier modifié. `main.rs` n'est pas touché : les branchements
nécessaires sont décrits en fin de note (**à intégrer**). Les interfaces
existantes (`NurserySlotState`, `slot_state`, `stage_key`, `action_key`,
`timer_key`, `header_hint_key`, `families_available`,
`families_completed_placeholder`, `format_countdown`, `timer_text`,
`family_reward`, `NurseryLayout`, `NestCardLayout`, `draw_nursery`) gardent
leur signature et les appels opérationnels de `main.rs` compilent sans
changement.

## Décisions, défauts corrigés et provenance

| Sujet | Décision / correctif | Provenance | Confiance |
|---|---|---|---|
| Six libellés d'action P=30 | `p30_action_key(0..5)` : Unlock, Breed, Instant, Place, Heal, Place ; `SlotAction::label` lit la clé `.LANG` | `research/73 §4.2` (table `165ac5c`) ; `docs/design/ui-reborn-libelles.md` | élevée sur la table ; **moyenne** sur la correspondance avec les états `IceAgeBreeding` |
| Motifs d'indisponibilité | `NurseryRefusal` → clés `.LANG` existantes `_Unlock1`, `_Full`, `_NoFamilies`, `_NoFamily`, `_NoRoom`, `_NeedAdult` ; `InsufficientFunds` sans texte, son `sfx_ui_denied` | checklist 05 ; `research/73 §5` ; libellés `.LANG` | élevée sur l'existence des clés ; **moyenne** sur le déclencheur de `_NoRoom`/`_NeedAdult` (non branché) |
| Choix de famille | `FamilyChoice` + `family_choices` depuis `Catalog::producers()` (`21_001`), libellé `element_label`, récompense `Catalog::production` ; repli localisé `MessageQuestionMark` | `reborn-core::Catalog` ; `research/08` ; aucune table de familles propre | moyenne |
| Horloge injectée | `timer_phase(now, échéance)` (`Before`/`At`/`After`), `format_remaining_at` (arrondi seconde supérieure), `timer_text_at` ; aucune lecture d'horloge système | `reborn-core::Nursery::tick/now_ms` ; `research/73 §9` (`825060`) | élevée sur la logique testée ; **moyenne** sur l'unité de `timer_or_value` |
| Incubation / accélération / expiration / soin | `slot_action_status` : œuf → `Instant` avant l'échéance, `Place` à/après ; bébé prêt (`Sick`) → `Place` avant, `Heal` à/après ; coût/solde optionnels refusent `Instant`/`Unlock` | `research/73 §4.2/§5` ; checklist 05 (capture #12/#13) | moyenne (sémantique des états à confirmer en jeu) |
| Nid plein / aucune famille | `breed_refusal` : `NoFreeSlot` (`_Full`) prioritaire, sinon `NoFamilies` | capture #10 ; checklist 05 | élevée sur les clés ; moyenne sur la règle |
| Boutons inactifs | **défaut corrigé** : `draw_button` forçait `enabled = true` dans `ui_reborn::action` ; il transmet désormais `status.enabled`. Une action désactivée n'ajoute plus de zone de touche ; le motif localisé s'affiche dans le détail | `ui_reborn::action(enabled)` ; même correctif que C40 | élevée (test) |
| Action visée | `nursery_hit` : chaque bouton/carte porte l'indice du nid touché, jamais la sélection courante ; la modale ouverte cible le nid sélectionné borné | dessin `hits.add` existant | élevée (test) |
| Popup P=4 et abandon | `sick_popup_text` (`MessageBreedingMenu_GotSick2`), `abandon_prompt_text` (`MessageBreedingMenu_Abandon`), `event_sound` (8 sons checklist 05) | `research/64 §3` ; checklist 05 | élevée sur les clés/sons, **non branché** |

## Tableau des cas de recette (fiche C46)

| # | Cas obligatoire | État initial / action | Attendu | Observé | Source | Confiance | Verdict | Test reproductible |
|---|---|---|---|---|---|---|---|---|
| 1 | Tous les emplacements | `Free`, `Egg`, `Sick`, `Locked`, `slot_action_status` | Unlock / Breed / Instant ou Place / Place ou Heal selon état et échéance | conforme | `research/73 §4.2`, `research/22` | moyenne | vérifié (module) | `slot_states_cover_empty_progress_ready_and_locked`, `slot_actions_cover_incubation_acceleration_expiry_heal_and_refusals` |
| 2 | Motifs d'indisponibilité | verrouillé, solde < coût, aucune famille, nid plein, `.LANG` vide | motif localisé ou refus sonore `sfx_ui_denied`, bouton désactivé | conforme pour le module ; `_NoRoom`/`_NeedAdult` sans déclencheur établi | `.LANG`, `research/74 §5.1` | élevée (clés) / basse (déclencheur) | vérifié (module) ; cas non branchés signalés | `refusals_are_localized_with_existing_keys_and_denied_sound`, `breed_refusal_covers_full_nest_and_missing_family` |
| 3 | Choix de famille | catalogue `21_001` avec 1 producteur, table vide, catalogue absent, clé `.LANG` absente | une entrée par producteur trié, libellé localisé, `?` si clé absente, récompense `21_001`, liste vide sinon ; sélection bornée | conforme (données synthétiques) | `Catalog::producers`, `.LANG` | moyenne | vérifié (module) ; **à intégrer** à l'écran | `family_choices_come_from_the_production_catalog_without_hardcoding` |
| 4 | Incubation et horloge injectée | `Egg`, échéance `10 000 ms`, horloge `9 999`, `10 000`, `10 001` | avant : `00:00:01 until ready` + `Instant` ; à/après : `00:00:00` + `Place` | conforme | `research/73 §5` | moyenne | vérifié (module) | `injected_clock_drives_deadline_before_at_and_after` |
| 5 | Accélération (`_Instant`) | œuf avant échéance, coût 5 / solde 4 ; coût inconnu | désactivé + `InsufficientFunds` si solde < coût ; actif si coût inconnu (aucun prix inventé) | conforme | checklist 05 ; `research/22` (coût non décodé) | moyenne | vérifié (module) | `slot_actions_cover_incubation_acceleration_expiry_heal_and_refusals` |
| 6 | Soin / maladie (P=4) | `Sick` avant échéance → `Place`, à/après → `Heal` ; `GotSick2` | `Find Baby` (Heal) après expiration ; popup `GotSick2` localisé ; son `sfx_ui_animal_sick` | conforme (module) ; popup non affiché dans `draw_nursery` | `research/64 §3`, checklist 05 | moyenne | vérifié (module) ; **à intégrer** | `slot_actions_cover_incubation_acceleration_expiry_heal_and_refusals`, `sick_popup_and_abandon_and_nursery_sounds_use_cache_keys` |
| 7 | Expiration et récupération | bébé prêt (`Sick`) `9 999` / `10 000` / `10 001 ms` ; abandon | `TimeTilSick` décroît jusqu'à `00:00:00` ; action `Heal` ; `MessageBreedingMenu_Abandon` ; sons `sfx_ui_animal_heal`, `sfx_ui_animal_abandon` | conforme | `research/73 §5`, checklist 05 | moyenne | vérifié (module) ; **à intégrer** | `injected_clock_drives_deadline_before_at_and_after`, `slot_actions_cover_incubation_acceleration_expiry_heal_and_refusals` |
| 8 | Changement de nid pendant une mise à jour | 938×522, 1280×720, 3440×1440 ; sélection 0 puis nid 2 ; modale sélection 2 puis 0 | `Action(2)` pour un clic sur le nid 2 ; `DetailAction(sel)` suit la sélection courante bornée ; actions de carte masquées sous la modale | conforme | `draw_nursery` / `hits.add` | élevée | vérifié (module) ; parcours souris réel **non testé** | `nursery_hits_target_the_touched_slot_and_follow_selection_changes` |
| 9 | Table P=30 des six libellés | codes 0…6 et `u32::MAX` | Unlock/Breed/Instant/Place/Heal/Place, `None` hors 0…5 | conforme | `research/73 §4.2` | élevée | vérifié (module) | `p30_action_keys_follow_the_decoded_six_state_table` |
| 10 | Régressions existantes | états, compteurs, compte à rebours brut, récompense, libellés, layout 938×522/1280×720 | comportement inchangé | conforme (13 tests verts, 171 tests crate) | code C11 | élevée | vérifié (module) | `cargo test -p reborn-app ui_nursery` |
| 11 | Panneaux P=4, P=19 et P=30 / HUD Collection-Breeding | aucun changement de mapping ; P=4 seulement helper | ne pas déplacer P=30 sans preuve | mapping inchangé ; P=19/P=30 non réconciliés | `research/74 §1.3` | moyenne | **inconnu / ouvert** | inspection `scene_ui.rs`/`main.rs` |
| 12 | Concordance visuelle 1:1 (1280×720, 938×522, format large) | aucune capture de référence ni police cache dans ce worktree | comparaison pixels | aucune observation comparable ; smoke mode 0 sans rendu texte | — | — | **non vérifié** | — |

Cas sans objet : paiement/réseau/sauvegarde (aucune simulation dans le
rendu) ; erreur d'E/S (aucune lecture de fichier dans `ui_nursery.rs`).

## Écarts ouverts

1. **Correspondance états `IceAgeBreeding` ↔ états/action P=30** : la
   transition œuf éclos / bébé prêt / bébé perdu est une inférence
   (`research/22`, `research/74`). L'échéance n'est pas lue depuis la
   sauvegarde : `timer_or_value` reste affiché brut dans `draw_nursery`.
   Gravité P1, responsable `reborn-core::breeding` + `ui_nursery`.
2. **Choix de famille et popup P=4 non affichés** : helpers purs seulement ;
   aucun écran de sélection ni popup GotSick branché. Gravité P1,
   responsable `ui_nursery.rs`/`main.rs`.
3. **Coûts d'accélération et de déblocage non décodés** : quand `cost` est
   `None`, le bouton reste actif (aucun prix inventé). Gravité P1.
4. **Mapping P=19/P=30 et bouton HUD** : non modifié, à trancher à l'écran
   (`research/74`). Gravité P0 pour la parité.
5. **Rendu 1:1** : non vérifié ; aucun cache ni capture dans ce worktree.

## Commandes réellement exécutées

```bash
rustfmt --edition 2021 crates/reborn-app/src/ui_nursery.rs
bash tools/agent.sh env cargo test --locked -p reborn-app ui_nursery
# 13 tests ui_nursery, 0 échec
bash tools/agent.sh env cargo test --locked -p reborn-app
# 171 tests, 0 échec
bash tools/agent.sh env cargo clippy --locked -p reborn-app --all-targets
# avertissements préexistants (ui_tutorial, main.rs) ; aucun avertissement
# ui_nursery après correction
./dev build
# OK
./dev smoke
# OK : mode 0, 120 images, 1321 FPS ; police 1_000 absente du cache,
# aucun rendu de texte vérifié
./dev guard
# OK
./dev agent check
# OK : build, tests workspace, Clippy, 143 tests outils Python
```

## Échecs et limites

- Aucune capture de référence, aucun cache local ni police dans ce worktree :
  le smoke synthétique ne valide ni le texte ni les zones tactiles réelles.
- `draw_nursery` utilise l'horloge injectée fournie par `reborn-core`
  (`nursery().now_ms()`) mais sans échéance établie ; les helpers d'échéance
  sont testés avec une échéance synthétique et restent **à intégrer**.
- Les libellés de sons (`event_sound`) suivent la checklist 05 ; leur
  déclenchement réel reste à brancher et à écouter.

## Branchements à intégrer (hors périmètre d'écriture)

1. **Action de nurserie avec horloge et refus** — appelant `main.rs`
   `nursery_activate` (l. 2619) et l'appel clavier `Enter` (l. 3949) /
   clic `Selection::NurseryAction(i)` (l. 5074). Symbole à appeler :
   `ui_nursery::slot_action_status(slot, now_ms, deadline_ms, family_count,
   cost, balance) -> SlotActionStatus` puis `ui_nursery::breed_refusal`.
   Entrées : `&NurserySlot`, `now_ms` injecté (`now`/`sess.simulation()
   .nursery().now_ms()`), échéance optionnelle issue du cœur, nombre de
   familles (`available_family_count`), coût/solde optionnels. Sorties :
   `SlotActionStatus { action, enabled, refusal }`. Erreur : aucune (fonctions
   totales) ; un refus joue `refusal_sound(refusal)` et affiche
   `refusal_text(&lang, refusal)`. Remplacer le `get_time()` du parcours par
   l'horloge injectée. Test de bout en bout : sauvegarde synthétique avec
   œuf à échéance `now + 1000 ms`, avancer `now` à `now + 999`, `+1000`,
   `+1001` et vérifier que l'action passe de `Instant` à `Place` sans changer
   l'emplacement sélectionné.
2. **Bouton désactivé** — déjà actif dès ce rebuild : `draw_nursery` transmet
   `status.enabled`, n'ajoute plus de hitbox pour une action refusée et
   affiche le motif dans la modale de détail. Aucun changement de signature.
3. **Choix de famille** — appelant futur de `Selection::NurseryAction(i)`
   quand `status.action == SlotAction::Breed` : lister
   `ui_nursery::family_choices(&lang, catalog)` et borner la sélection avec
   `family_selection`. Aucun prix/durée codé en dur ; le coût devra venir de
   `reborn-core` quand il sera décodé.
4. **Popup P=4 GotSick** — brancher `ui_nursery::sick_popup_text(&lang)` et
   `event_sound(NurseryEvent::Sick)` sur l'événement de maladie de la
   sauvegarde (aucun événement produit par `reborn-core` aujourd'hui ; à
   ajouter côté cœur, hors C46).
5. **Sons d'éclosion/famille** — appeler `event_sound(NurseryEvent::EggHatched /
   BreedingComplete / FamilyComplete / Place / Heal / Abandon / Denied)` aux
   points d'action existants ; vérifier au journal.

## Prochaine vérification

1. Intégrer les points 1–5 dans un lot d'intégration, relancer
   `./dev build` / `./dev smoke` avec un cache local et capturer la nurserie à
   1280×720, 938×522 puis un format large pour confronter les captures #10–#13
   à une référence fournie.
2. Confirmer en jeu le sens de `IceAgeBreeding.state` / `timer_or_value` et
   la correspondance avec les actions P=30 avant de brancher l'échéance réelle.
3. Trancher P=19/P=30 et le HUD Collection/Breeding (`research/74 §1.3`) sans
   modifier le mapping actuel.
