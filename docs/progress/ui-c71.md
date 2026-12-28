# C71 — Mini-jeux, pause, résultats et records (P=52, 68, 69, 89)

- **Branch** : `agent/ui-lot-c60-c69` — **base** :
  `bdc80975bfdcb7a7863b254fca6d4e08b3fec800`.
- **Prérequis C70 vérifié** : `docs/progress/ui-c70.md` et commit `a748f52`
  présents sur la base ; aucun écart de dépendance.
- **Chemins** : `crates/reborn-app/src/ui_minigames.rs` (helpers `Nav`,
  `replay`, `counters_are_zero` + module de tests `c71_tests`) et cette note.
  Aucun autre fichier, aucun manifeste, aucune CI, aucun `main.rs`.
- **Sources** : `research/64-ui-panneaux.md` (lignes 52, 68, 69, 89), code
  `ui_minigames.rs` et `reborn_core::minigames` (états de jeu), clés `.LANG`
  vérifiées en lecture seule dans `~/iav-cache/lang/22.pak_000.bin` :
  `Minigame_Minigame_KungFuScrat_Playagain`, `Minigame_KungFuScrat_MoreRewards`,
  `Minigame_KungFuScrat_NewHighScoreTitle`,
  `Minigame_KungFuScrat_NewHighScoreSubtitle`,
  `Minigame_KungFuScrat_NewHighScoreTitle`, `Minigame_KungFuScrat_Jackpot_Title`,
  `MessageCoppa_Jackpot`, `Minigame_SidDiving_NewRecord`,
  `Minigame_SidseggRescue` (toutes présentes). Confiance élevée sur la présence
  des clés ; moyenne sur le rôle de P=68 (jackpot) et P=89 (fin Sid).
- **Séparation état/rendu** : toute la logique testée ici vit dans
  `reborn-core` (score, stats, chronomètre, pause, record) ou dans des helpers
  purs de `ui_minigames.rs` ; `draw_*` ne fait que dessiner.

## Décisions

1. **Égalité ≠ nouveau record** : `MiniGameProgress` n’accorde `new_record`
   que si le score est strictement supérieur (`self.score > best`) ; le test
   vérifie l’égalité, le score inférieur et le score supérieur, sans déplacer
   cette règle dans le rendu.
2. **Perte de focus** : `Nav::focus_lost()` efface le drapeau ; `Nav::activate()`
   rend `None` tant qu’une nouvelle navigation n’a pas eu lieu. Un clic souris
   (`Nav::select`) borne l’index et ne rend pas le focus clavier. Liste vide :
   `next(0)`/`prev(0)` effacent le focus (aucune activation différée).
3. **Dernier instant** : un coup à l’instant t est compté, `kung_fu_show_results(t)`
   ferme la phase ; tout coup ou raté ultérieur est refusé
   (`RunError::InvalidState`). Le chronomètre vaut exactement t.
4. **Reprise (pause)** : le temps passé en pause est exclu du chronomètre
   (`pause(200)` → `resume(700)` → fin à 1 000 ⇒ `elapsed_ms = 500`). Une
   reprise sans pause est refusée (aucun double décompte).
5. **Rejouer (P=52)** : `replay(&MiniGameProgress) -> MiniGameRun` repart en
   `PlayMode::Practice`, compteurs neufs (`counters_are_zero`). Le gain de la
   partie précédente n’est jamais rejoué : l’entraînement refuse tout payout
   (`RunError::PracticeReward`) et la fin sans payout n’ajoute rien au total.
6. **Interfaces existantes préservées** : seuls des symboles nouveaux sont
   ajoutés ; `draw_menu`, `draw_play`, `draw_pause`, `draw_result` et les
   tests existants sont inchangés.

## Panneaux C21 contrôlés

| P | Rôle (C21) | État dans le client | Limite |
|---|---|---|---|
| 52 | Fin de mini-jeu (rejouer) | écran de résultat + `replay()` (entraînement, sans gain) | pas de route payante : coût d’entrée non décodé (PC-20) |
| 68 | Jackpot mini-jeu / COPPA | non intégré (aucun panneau) | contenu et déclencheur non établis |
| 69 | Nouveau record | partiellement : `draw_result` affiche `Minigame_SidDiving_NewRecord` si `new_record` | les trois libellés du panneau (`NewHighScoreTitle`/`Subtitle`/`SubtitleNoCoppa`) ne sont pas rendus par un panneau dédié |
| 89 | Fin de mini-jeu Sid’s egg | écran de résultat commun (une seule ligne de score) | variantes propres à Sid non intégrées |

## Tableau des cas

| Accès et état | Action | Attendu | Observé | Verdict et reproduction |
|---|---|---|---|---|
| Fin de partie, score = record | finir | pas de nouveau record | `new_record == false`, record inchangé | vérifié `tie_is_not_a_new_record_and_a_higher_score_is_one` |
| Fin de partie, score < record | finir | pas de record | `new_record == false` | vérifié, même test |
| Fin de partie, score > record | finir | nouveau record | `new_record == true`, record mis à jour | vérifié, même test |
| Dernier instant | coup à t = fin | compté | score 7, `elapsed_ms 1000` | vérifié `last_instant_hit_counts_and_later_hit_is_refused` |
| Après la fin | coup ou raté | refusé | `Err(InvalidState)` | vérifié, même test |
| Pause / reprise | pause 200, reprise 700 | temps de pause exclu | `elapsed_ms 500` | vérifié `pause_and_resume_keep_the_chronometer_without_paused_time` |
| Reprise sans pause | `resume` | refus | `Err(InvalidState)` | vérifié, même test |
| Perte de focus | `focus_lost` | aucune activation | `activate() == None` | vérifié `focus_loss_blocks_deferred_activation_until_new_navigation` |
| Clic souris | `select(9, 3)` | borne l’index, pas de focus | `2`, `focus false` | vérifié, même test |
| Navigation après perte | `next(3)` | focus rendu | `Some(0)`, `activate() == Some(0)` | vérifié, même test |
| Liste vide | `next(0)` | rien d’activable | `None`, focus effacé | vérifié, même test |
| P=52 rejouer | `replay` | compteurs à zéro | `Practice`, score 0, `counters_are_zero` | vérifié `replay_resets_counters_and_never_repeats_the_previous_gain` |
| P=52 rejouer | fin avec payout | refus (aucun second gain) | `Err(PracticeReward)` | vérifié, même test |
| P=52 rejouer | fin sans payout | aucun ajout | `payout None`, score 5, record 40 conservé | vérifié, même test |

Exclusions justifiées : aucune comparaison visuelle (captures d’inventaire
`—`), aucun paiement ni coût d’entrée (non décodé, PC-20), P=68 et les
variantes Sid de P=89 ne sont pas branchés → **à intégrer**.

## Branchement attendu (à intégrer par le coordinateur)

- Remplacer les triplets `(arcade_sel, arcade_focus)`,
  `(arcade_pause_sel, arcade_pause_focus)`, `(arcade_result_sel,
  arcade_result_focus)` de `main.rs` par des `ui_minigames::Nav`, en appelant
  `focus_lost()` sur perte de focus et `select(i, len)` au clic.
- P=52 : `MinigameReplay` appelle `ui_minigames::replay(sess.progress(game))`
  (déjà `start_minigame_practice` dans `main.rs`) et ne crédite jamais le
  payout précédent.
- P=68/P=69/P=89 : livrer les variantes comme écrans dédiés (fiche à ouvrir
  par le coordinateur).
- Gestion d’erreur : `RunError` rendue par le cœur (`PracticeReward`,
  `InvalidState`, `TimeWentBackwards`), jamais avalée par le rendu.

## Commandes réellement lancées

```bash
rustfmt --edition 2021 crates/reborn-app/src/ui_minigames.rs
bash tools/agent.sh env cargo test --locked -p reborn-app ui_minigames
# test result: ok. 12 passed; 0 failed; 0 ignored
bash tools/agent.sh env cargo test --locked -p reborn-app
# test result: ok. 368 passed; 0 failed; 1 ignored
python3 tools/infra/links.py     # aucun lien local manquant
./dev guard                      # exit 0
./dev agent check                # voir note de lot
```

Échecs : un échec initial du test de navigation (`next(0)` laissait le focus
actif) corrigé dans `Nav::next`/`Nav::prev` ; tests relancés avec succès.
Limites : identité visuelle, souris/tactile réels, sons et comportement
original **non vérifiés** ; les récompenses monétaires réelles restent non
décodées (aucune valeur inventée).
