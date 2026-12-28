# Checklist — mini-jeux, Dino World et loterie

Source : [research/30-interface-1to1.md](../../../research/30-interface-1to1.md)
§4, §7 ; notes W1/U1 (`docs/progress/app-integration.md`).

## Écrans attendus

- [ ] **Menu des mini-jeux** (superposé `M` dans le client actuel).
- [ ] **Kung Fu Scrat** : HUD score/temps/combo, vagues, frappe, manqué,
      pause, résultats.
- [ ] **Sid's Egg Rescue** : HUD score/profondeur, bulle, plongée, résultats.
- [ ] **Dino World** (déblocage lu dans `21_018`, `dino=25/35`).
- [ ] **Loterie / chasse au trésor** (`Lottery_*`).

## Éléments d'interface

- [ ] Menu : noms des jeux, état verrouillé/débloqué (niveaux `21_018`),
      record éventuel.
- [ ] HUD de jeu : score, temps, combo (`Minigame_KungFuScrat_HUD_Score/Time/Combo`).
- [ ] Écran de pause et écran de résultats (score, gain ou absence de gain).
- [ ] Loterie : titre/info (`Lottery_TreasureHunt_Info_Title`), roue.
- [ ] Aucun libellé de diagnostic.

## Clés `.LANG`

- `Minigame_*` (74 clés, §4 ; ex. `Minigame_KungFuScrat_HUD_Time/Combo`).
- `Lottery_*` (34 clés, §4 ; ex. `Lottery_TreasureHunt_Info_Title`).
- Confiance élevée sur l'existence, moyenne sur l'affichage par écran.

## Tables et sons

- Tables : `21_018` (mini-jeux/social : `KUNG_FU_SCRAT`,
  `SID_DIVING_MINIGAME`, `DINO_WORLD`, niveaux de déblocage), `21_020`
  (publicités/loterie). Confiance élevée sur `21_018` (`parse_unlock_rules`,
  recherche/28 §5.1).
- Sons : `sfx_ui_daily_bonus`, banques `MC` et `UI` (`sfx_scrat_*`,
  `sfx_lottery_*`, `sfx_roulette_tick` — attention : libellé avec espace
  parasite dans le manifeste, recherche/41), `sfx_ui_open`/`sfx_ui_close`,
  `sfx_ui_level_up` (client actuel à la fin de partie).

## Transitions

- [ ] Ouverture/fermeture du menu : `sfx_ui_open`/`sfx_ui_close`.
- [ ] Démarrage/arrêt d'une partie : transition et musique de mini-jeu
      (`m_minigame_*` du manifeste, à confirmer par capture).
- [ ] Fin de partie : transition vers résultats, son de victoire/échec
      (`sfx_lose`/`sfx_win` à confirmer).

## Actions de test

| Action | Effet attendu |
|---|---|
| `M` | menu mini-jeux ouvert, `sfx_ui_open` |
| `1` / `2` | lance Kung Fu Scrat / Sid's Egg Rescue (mode entraînement) |
| `Espace` | vague / frappe / bulle selon le jeu |
| `X` (Kung Fu) / `Bas` (Sid) | manqué / plongée |
| `P` | pause/reprise |
| `Entrée` | résultats, score enregistré |
| `Échap`/`M` | fermeture, `sfx_ui_close` |
| Jeu verrouillé | accès refusé, état de déblocage affiché |

## Scénario H2

```json
{
  "scenarios": [
    {"name": "menu_minijeux", "original": "orig/11-menu-minijeux.png", "reborn": "client/11-menu-minijeux.png"},
    {"name": "kungfu_scrat_hud", "original": "orig/11-kungfu-hud.png", "reborn": "client/11-kungfu-hud.png", "crop": [0, 0, 1280, 140]},
    {"name": "kungfu_scrat_resultats", "original": "orig/11-kungfu-resultats.png", "reborn": "client/11-kungfu-resultats.png"}
  ]
}
```

## Critères de réussite

- [ ] Paires original/Reborn de même résolution et même état de partie ;
      seuil strict passe (ou relâchement justifié).
- [ ] Niveaux de déblocage et libellés conformes à `21_018`/`.LANG`.
- [ ] HUD de jeu lisible et sons associés vérifiés au journal.
- [ ] Aucun barème de récompense inventé (`RewardScale::default` actuel,
      W1 refuse les paiements devinés) : documenter l'écart en attendant la
      valeur décodée.

## Limites et points à confirmer

- Barèmes de récompense et réglages distants non décodés (W1/U1).
- Musique/sons de mini-jeu non vérifiés en fenêtre ; manifeste contient des
  libellés `sfx_lottery_*`/`sfx_shake_*` absents des chaînes du binaire
  (recherche/30 §7).
- Aucune capture de référence ; Dino World et loterie absents du client
  actuel.

## Exécution V8 (26 décembre 2026, base `5710733`)

Captures locales : `~/iav-validation/restants/18-minijeux-touche-M.png`,
`19-minijeux-touche-1.png`, `25-minijeux-touche-M-938x522.png` ; journal
`~/.local/state/reborn/agent/validation-restants/client.log`.

- [ ] `M` : **toujours cassé** (P0). Ouverture (`main.rs` l. 2481-2482) puis
      fermeture dans la même image (`l. 2658-2666`). `18-` identique à
      `15-village.png` (0 px divergent à 1280×720) ; à 938×522, écart de
      544 px (0,111 %) dû à l'animation, sans superposé.
- [ ] `1`/`2`, `Espace`, `X`, `Bas`, `P`, `Entrée` : sans effet hors
      superposé (`19-` identique au village). HUD, pause et résultats
      inatteignables.
- [ ] Dino World : absent de l'application (`DinoWorldProgress` existe dans
      `reborn-core`, non branché) ; paliers 25/35 visibles seulement dans le
      panneau `L`.
- [ ] Loterie : absente (aucun panneau ; `Currency::LotteryTier*` et
      `sfx_lottery_*` dans le noyau seulement).
- [x] Barèmes : `RewardScale::default()` — aucun paiement inventé (limite
      documentée).
- Détail et corrections : [rapport-v8.md](rapport-v8.md), §11 et §4.1.

## Exécution V9 (26 décembre 2026, base `e07c9e3`, R7 intégrée)

Captures locales : `~/iav-validation/post-r7/captures/06-minijeux-touche-m.png`,
`07-minijeux-touche-1.png`, `15-minijeux-touche-m-938x522.png` ; H2
`~/iav-validation/rapport-post-r7.json`.

- [ ] `M` : **toujours cassé** (P0 ouvert). Ouverture `main.rs` l. 2450-2452
      puis fermeture dans la même image l. 2629-2630. `06-` identique à
      `03-boutique.png` (SHA-256 `52c4b6cc58c9a8d7…`) ; à 938×522, `15-`
      identique à `12-boutique-938x522.png` (SHA-256 `99919404a2a4a411…`).
      H2 `m_egal_boutique_1280`, `m_egal_boutique_938` : `pass`, 0 px.
- [ ] `1` après `M` : `07-` identique à `03-boutique.png` (H2
      `touche1_egal_boutique_1280` `pass`, 0 px) ; HUD, pause et résultats
      inatteignables.
- [ ] Dino World et loterie absents ; barèmes non décodés
      (`RewardScale::default`), aucun paiement inventé (conforme W1).
- Glyphes sains : 0 pixel magenta.
- Détail : [rapport-v9.md](rapport-v9.md), §P0 2.
