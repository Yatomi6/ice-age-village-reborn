# C44 — Complétion et réception des récompenses

Branche `agent/ui-c44`, base `6c4c3e2aa4c03dc619d7423600a7b445af60e658` (main propre,
à jour, « Intègre C43 et attribue C44 »). Prérequis C43 vérifié ancêtre de `HEAD` :
`60746ee` puis `2440222` ; `./dev agent conflicts --mine` : 0 chemin partagé.
Aucune session Ghidra, aucun cache local modifié (`.LANG` lu en lecture seule, sortie
temporaire dans `/tmp/c44-lang`, hors Git). Fixtures de test synthétiques.

## Périmètre livré

- `crates/reborn-app/src/ui_completion.rs` : modèle pur `CompletionQueue` (file des
  fenêtres de complétion, attribution cumulée, acquittement, reprise) + 7 tests neufs
  (15 au total dans le module).
- `docs/progress/ui-c44.md` : cette note.

Aucun autre fichier modifié. Néant hors périmètre (`main.rs`, `ui_shop.rs`,
`reborn-core`, `reborn-formats` non touchés).

## Décisions et provenance

| Sujet | Décision | Provenance | Confiance |
|---|---|---|---|
| Notification ≠ attribution | `CompletionQueue::notify`/`on_reward`/`on_rewards` ne créditent rien : le crédit est fait une seule fois par `Session::collection_event` ; la file d'affichage consomme la liste `Vec<CollectionReward>` retournée | `research/31-collections-evenements.md` §1.3 : `FUN_00830428` (file de notification) et `FUN_004cbb10` (crédit pièces/glands/jetons + bonus) sont deux étapes ; `crates/reborn-core/src/game.rs` `collection_event` (crédite puis `take_rewards`/`take_notifications`) | élevée |
| File des fenêtres | `VecDeque<Completion>` privée, une seule fenêtre visible (`front`), ordre du cœur conservé, une fenêtre par appui | `main.rs` 3757-3794 et 5165-5166 (comportement existant) | élevée |
| Récompenses cumulées | Registre `credited` + `totals()` (somme coins/glands) ; `balance_after` applique `credit_capped` dans l'ordre du cœur | `crates/reborn-core/src/simulation.rs` `Simulation::credit` → `credit_capped` ; plafond `0x7ff89ec0` (`research/31` §1.3 remarque `FUN_008085cc`) | élevée |
| Acquittement | `acknowledge` (OK/Entrée/clic) et `back` (retour/Échap) retirent exactement une fenêtre ; `acknowledged` retient les fenêtres vues, `granted` les collections déjà prises | `main.rs` 3757 (`completion.pop_front()`) et 3787 (Entrée/Espace/clic) | élevée |
| Aucune récompense déjà prise ne revient | `notify` refuse un doublon en file ou déjà acquitté ; `on_reward` refuse une collection déjà dans `granted` (ni crédit ni fenêtre) | `CollectionLog::on_event` (saute les collections complètes) + `CURRENCY_CAP` | élevée (règle) ; le cœur ne persiste pas de marqueur « déjà vue » (limite C43) |
| Reprise après interruption | `CompletionQueue::resumed(log)` marque comme acquittées et déjà prises toutes les collections complètes du `CollectionLog` ; aucune fenêtre ni crédit n'est rejoué | `collection_event` vide `take_notifications` ; la sauvegarde `IceAgeCollections` ne persiste que états + drapeaux (`research/31` §1.4) | élevée (règle) ; comportement du client original non observable sans capture |
| Partage (`T`) | `share_target` ne cible que la collection de tête, sans consommer la fenêtre ; `None` pour un succès ou une file vide | `main.rs` 3792-3796 (`T` journalise seulement) | élevée |
| Montants | Aucun montant ni libellé en dur : `CollectionReward` du cœur et montants `21_012` (`def.reward`, `def.acorns()`) | `research/31` §1.2 | élevée |

## Défauts/corrections

Aucun défaut établi n'était présent dans `ui_completion.rs` pour la file : le
comportement vivait en variables `VecDeque<Completion>` de `main.rs` sans garde
d'acquittement (re-notification possible au rejeu, registre de crédit absent). Le
modèle ajouté couvre ces cas sans modifier les interfaces existantes (`Completion`,
`collection_completion_texts`, `draw_completion` inchangés).

## Panneaux C21 contrôlés (23, 37, 70)

| P | Rôle (C21) | Clés `.LANG` vérifiées dans le cache local (lecture seule) | Traitement C44 | Confiance | Verdict |
|---|---|---|---|---|---|
| 23 | Popup collection terminée (`562478`, 8 bras) | `MessageCollectionComplete_Title` = « CONGRATULATIONS! », `_Desc`, `_Button_OK`, `_Button_Share`, `MessageCollectionComplete_Reward` = « REWARDS! » ; `MarketCollectionReward_Reward` = « Reward » (autre popup récompense) | `draw_completion` + `collection_completion_texts` utilisent exactement ces clés ; `completion_reward_line_keeps_original_format` et `completion_texts_follow_core_reward_availability` couvrent le rendu texte | élevée sur les clés ; visuel non vérifié | vérifié (texte) / non vérifié (rendu) |
| 37 | Variante de P=23 (titre seul, `563110`) | `MessageCollectionComplete_Title` | Même texte de titre via `collection_completion_texts` (`title`) ; aucune branche distincte dans le client | moyenne (rôle) | non vérifié (aucune capture ni parcours distinct) |
| 70 | « Félicitations » (`5649e0`, 2 chaînes, `CONGRATULATIONS!`) | `MessageCollectionComplete_Title` | Même titre ; aucun panneau séparé côté client, rattaché au popup de collection | moyenne (`research/64` : contexte d'ouverture non tranché) | inconnu (contexte d'ouverture à trancher à l'écran) |

P=30/P=13/P=19 ne sont pas touchés (reste `research/74` §1.3).

## Cas de recette

| # | Cas | Chemin d'accès | État initial | Action | Attendu | Observé | Source | Confiance | Verdict | Test |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | Deux complétions dans la même image | `CompletionQueue::on_rewards`, `CollectionLog::on_event` | 2 collections partageant `ani_shared`, états 0 | un événement `ani_shared` (stade 4) | 2 récompenses du cœur, 2 fenêtres en file dans l'ordre, `totals = (25000, 15)` | Conforme | `CollectionLog::on_event` | élevée | vérifié | `two_completions_in_one_frame_queue_two_windows_and_credit_both` |
| 2 | File des fenêtres | `front`, `pending`, `len` | file de 2 | lecture | ordre `collect_alo`, `collect_alto` ; tête affichée seule | Conforme | `main.rs` 5165 | élevée | vérifié | idem 1 |
| 3 | Récompenses cumulées | `totals`, `credited` | file de 2 | lecture | somme `25000` pièces / `15` glands, 2 entrées | Conforme | `Simulation::credit` | élevée | vérifié | idem 1 |
| 4 | Solde avant/après | `balance_after` | solde `1000`/`40` | attribution des 2 récompenses | `26000`/`55` (plafond du cœur respecté) | Conforme | `credit_capped` | élevée | vérifié | idem 1, `cumulative_balance_respects_the_core_currency_cap` |
| 5 | Retour arrière | `back` | file de 2 | `Échap`/retour | consomme 1 fenêtre, tête = 2ᵉ, montants inchangés ; 3ᵉ `back` → `false` (l'appelant ferme) | Conforme | `main.rs` 3758 | élevée | vérifié | `back_acknowledges_one_window_and_keeps_the_queue_order` |
| 6 | OK / clic / double activation | `acknowledge` | file de 2 | deux appuis successifs | une fenêtre par appui, ordre, puis `None` | Conforme | `main.rs` 3757/3787 | élevée | vérifié | `share_target_only_for_collection_front_and_one_ack_per_press` |
| 7 | Aucune récompense déjà prise ne revient | `on_rewards`, `notify` | 2 fenêtres acquittées | rejeu de la même liste de récompenses + `notify` | 0 fenêtre, `totals` et solde inchangés ; cœur : `on_event` → vide | Conforme | `CollectionLog::on_event` | élevée | vérifié | `acknowledged_reward_never_returns` |
| 8 | Interruption / reprise | `CompletionQueue::resumed` | 2 collections complètes, file mémoire perdue | reprise puis rejeu des récompenses | file vide, complet acquittés, ni fenêtre ni crédit ; nouvelle collection encore notifiée | Conforme | `collection_event` (vide `take_notifications`), sauvegarde sans file | élevée (règle) ; original non observable | vérifié (modèle) | `resumed_queue_never_replays_granted_rewards` |
| 9 | Notification vs attribution | `notify`, `on_reward`, `totals` | file vide | notifier un succès | aucune récompense attribuée (`totals=0`, solde inchangé), pas de partage | Conforme | `research/31` §1.3 | élevée | vérifié | `notification_is_distinct_from_attribution` |
| 10 | Drapeau monde (récompense bloquée) | cœur `on_event` + `on_rewards` | drapeau `[1,0]` | événement `ani_shared` | cœur ne produit rien ; file vide, solde inchangé | Conforme | `CollectionLog::on_event` | élevée | vérifié | `notification_is_distinct_from_attribution` |
| 11 | Doublon en file | `notify` | 1 succès en file | re-notifier le même succès | `false`, pas de doublon ; après acquittement refusé encore | Conforme | `main.rs` | élevée | vérifié | `notification_is_distinct_from_attribution` |
| 12 | Partage (`T`) | `share_target` | file de 2 / succès / vide | lecture | `Some("collect_alo")` puis `Some("collect_alto")`, `None` pour succès/vide ; fenêtre non consommée | Conforme | `main.rs` 3792 | élevée | vérifié | `share_target_only_for_collection_front_and_one_ack_per_press` |
| 13 | Erreur / récompense indisponible (collection inconnue, incomplète) | `collection_completion_texts`, `reward_status` | famille inconnue ou partielle | lecture | pas de ligne de récompense, ni identifiant brut | Inchangé (C43) | `research/74` §5.2 | élevée | vérifié | `unknown_family_uses_generic_localized_label_not_raw_identifier`, `completion_texts_follow_core_reward_availability` |
| 14 | Annulation (aucune fenêtre) | `back` | file vide | retour | `false`, l'appelant ferme le panneau | Conforme | `main.rs` 3756-3778 | élevée | vérifié | `back_acknowledges_one_window_and_keeps_the_queue_order` |
| 15 | Rendu visuel 1:1 du popup (1280×720, 938×522, large) | `draw_completion` | aucune capture appariée fournie (« Captures de l'inventaire — — ») | comparaison | — | Aucune référence de popup dans le matériel fourni | `docs/design/inventaire-captures.md` | — | non vérifié | protocole `research/74` §5.4 |
| 16 | Souris / tactile / relâchement hors cible | client | — | clic, appui | — | Non testé (pas de session graphique dans ce lot) | — | — | non vérifié | — |
| 17 | P=37 / P=70 variantes distinctes | client | — | — | — | Aucune branche distincte côté client ; contexte d'ouverture P=70 non tranché | `research/64` l. 119/152 | moyenne | inconnu | — |

## Branchement à intégrer (hors périmètre C44)

Le parcours réel (`main.rs`) utilise encore `std::collections::VecDeque<Completion>` :

1. **Remplacer** `let mut completion = std::collections::VecDeque::new();` (l. 3193)
   par `let mut completion = ui_completion::CompletionQueue::new();`. Aucune erreur
   possible.
2. **Chargement de session** (après `Session::load`, l. 3005) : initialiser par
   `ui_completion::CompletionQueue::resumed(sess.collections())` pour qu'une collection
   complète enregistrée ne rejoue ni fenêtre ni crédit.
3. **Attribution** (`attempt_buy` l. 1708, `place_inventory_item` l. 1812, et l. 4036) :
   remplacer la boucle `completion.push_back(...)` par `completion.on_rewards(&rewards)`
   (entrée : `&[CollectionReward]` retourné par `sess.collection_event` ; sortie : nombre
   de fenêtres ajoutées ; le son `sfx_ui_collection_complete` est joué si > 0). Le crédit
   reste fait uniquement par le cœur.
4. **Succès** (l. 3526) : `completion.notify(Completion::Achievement(ach))` (retour
   booléen pour `sfx_achievement`).
5. **Popup** (l. 3561, 3757, 3787, 3794, 4037, 4131, 5165) : `!completion.is_empty()` →
   `!completion.is_empty()` inchangé ; `completion.pop_front()` → `completion.back()`
   pour Échap/retour (le `if` retombe sur la fermeture de panneau quand `false`) et
   `completion.acknowledge()` pour Entrée/Espace/clic ; `completion.front()` pour
   `draw_completion` ; `completion.share_target()` pour la touche `T` (remplace le
   `matches!(completion.front(), Some(Completion::Collection(_)))`).
6. **Test de bout en bout attendu** après intégration : deux collections complétées par
   un même événement (ou deux événements dans la même image) → deux popups successifs,
   solde crédité une seule fois des deux montants (`sess.simulation().balance(0/1)`),
   retour/OK consomment une seule fenêtre, reprise de sauvegarde → aucun popup rejoué.

## Vérifications réellement exécutées

Depuis `agent/ui-c44` :

```bash
git status --short            # propre à la base (6c4c3e2), puis 1 fichier modifié
git rev-parse HEAD            # 6c4c3e2aa4c03dc619d7423600a7b445af60e658
./dev agent conflicts --mine  # 0 shared path(s)
rustfmt --edition 2021 crates/reborn-app/src/ui_completion.rs
rustfmt --edition 2021 --check crates/reborn-app/src/ui_completion.rs  # OK
bash tools/agent.sh env cargo test --locked -p reborn-app ui_completion
# → 15 passed; 0 failed (8 C43 + 7 C44)
bash tools/agent.sh env cargo test --locked -p reborn-app
# → 158 passed; 0 failed
bash tools/agent.sh env cargo clippy --locked -p reborn-app --all-targets
# → 0 avertissement sur ui_completion.rs (avertissements préexistants ailleurs)
```

```bash
./dev build                   # OK (2 avertissements préexistants hors module)
./dev smoke                   # OK : 120 frames, mode 0, commit 6c4c3e2
./dev agent check             # exit=0 (build, tests, Clippy, garde, liens, 143 tests Python)
```

`xvfb-run` indisponible sur la machine : `./dev smoke` lancé directement (affichage
présent). Aucun échec de test ni de garde.

## Limites et prochaine vérification

- Le parcours réel (`main.rs`) n'est pas encore rebranché sur `CompletionQueue` :
  « à intégrer » (voir ci-dessus).
- Aucune capture appariée du popup de complétion : rendu, géométrie, zones tactiles et
  contraste restent « non vérifié » (`docs/validation/06-collections.md`).
- P=37 et P=70 ne sont pas distingués du popup P=23 (clés identiques dans le cache
  local) ; le contexte d'ouverture de P=70 reste à trancher à l'écran (`research/64`).
- `CompletionQueue` ne persiste pas la file : une notification non vue à la fermeture est
  perdue (même comportement que `CollectionLog::take_notifications`), le crédit reste
  acquis — vérifier ce point sur le client original si une capture/vidéo le permet.
- Prochaine vérification : lot d'intégration `main.rs` ci-dessus, puis protocole visuel
  `research/74` §5.4 (938×522, 1280×720, format large, EN/FR).
