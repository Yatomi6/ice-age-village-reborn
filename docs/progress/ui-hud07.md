# HUD07 — Jauge XP et temporisation

Remise du 28 décembre 2026, base `bdc80975bfdcb7a7863b254fca6d4e08b3fec800`,
branche `agent/ui-lot-shop-hud-2`, worktree `ui-lot-shop-hud-2`.
Écriture limitée à `crates/reborn-app/src/ui_hud.rs` et à cette note.
Travail sans Ghidra, sans capture, sans cache ; tests synthétiques à horloge
injectée.

## Réserves SRC04 rappelées avant modification

- **Nom et XP** : les états du fondu sont documentés (`name_alpha`, `xp_alpha`,
  bornes `49a844–4a9cac` et `4c3df0–4c3e30`) ; « le pas, la durée et les
  événements qui le déclenchent restent incertains » — HUD07 teste donc les
  transitions **sans figer une durée supposée** : le pas unitaire est isolé
  dans une seule constante et signalé comme hypothèse.
- **Ancrages** : conventions de résolution hors périmètre (HUD01/GEO01).
- Aucun autre état de présentation modifié (portrait, badge, tiroirs).

## Décisions

1. **Aucun défaut établi dans `xp_geometry`** — la fonction applique la règle
   décodée : `ratio` borné à `[0, 1]` (NaN → 0), remplissage
   `tronc(L × ratio)`, pourcentage `tronc(100 × ratio)`, niveau 1 omis, niveau
   2 à 0 % omis, stylo `x + tronc(L/2) + 5` (`research/68` §5, `research/63`
   `59abd4–59ac0c`). Vérifié aux quatre tailles utiles ; **aucune modification**
   de la géométrie.
2. **Aucun défaut établi dans `ProgressFlash`** — le fondu repart de `500`
   (`FADE_SPAN`) à chaque gain (comparaison lexicographique `(niveau, xp)`,
   donc une montée de niveau avec XP remise à zéro compte comme un gain),
   décroît de `Δ × 1000` par passe et se borne à `−500` (`FADE_INIT`). Le temps
   est **injecté** (`seconds`) : `ProgressFlash::tick` ne lit aucune horloge ;
   le client transmet `get_frame_time()` (`main.rs` l. 5794) uniquement quand
   aucun panneau, mini-jeu, modale ou popup n'est ouvert — d'où un **gel**
   plutôt qu'une remise à zéro pendant ces interruptions, et un fondu
   déclenché à la reprise si un gain est survenu pendant le gel.
3. **Durée supposée isolée** — le pas « 1000 unités par seconde » n'est pas
   prouvé (`research/68` §5 : `UI[a00] = UI[a00] − UI[cc0]`, la valeur de
   `UI[cc0]` pour un delta donné reste à confirmer, propriétaire RG1).
   `FLASH_DECAY_PER_SECOND` (1000) et `FLASH_DURATION_S`
   (`(FADE_SPAN − FADE_INIT) / FLASH_DECAY_PER_SECOND` = 1,0 s) portent
   désormais l'hypothèse en un seul endroit ; un tick différent ne change ni
   les bornes `name_alpha`/`xp_alpha` ni les seuils.
4. **Deltas dégénérés explicites** — `seconds` négatif ou `NaN` ne fait pas
   avancer le fondu (`f32::max` renvoie l'autre opérande), un delta infini le
   termine (`FADE_INIT`). Comportement documenté par commentaire et test.
5. Aucun branchement `main.rs` ; signatures conservées.

## Constats et mesures

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| 1 | Premier tick sans gain (niveau 3, xp 10) | `main.rs` l. 5794 | `ProgressFlash::tick`, `name_alpha`, `xp_alpha` | `game.level`, `game.xp`, `get_frame_time()` | Nom plein, barre XP absente | `a00 = −500`, nom 255, XP 0 | Élevée (test) |
| 2 | Premier gain (xp 12) | idem | idem | idem | Fondu relancé, nom masqué, barre pleine | `a00 = 500`, nom 0, XP 255 | Élevée (test) |
| 3 | Décroissance de 0,25 s | idem | `ProgressFlash::tick` | delta injecté | `a00 = 250` | `250` ; XP 127,5 ; nom 0 | Élevée (test) |
| 4 | 0,75 s de ticks à 60 i/s | idem | idem | idem | Nom revenu, barre XP éteinte | `a00 ≈ −500` (±0,01 d'accumulation), nom 255, XP 0 | Élevée (test) |
| 5 | Deuxième gain pendant la décroissance | idem | idem | idem | Fondu relancé, jamais cumulé | `200 → 500` | Élevée (test) |
| 6 | Montée de niveau `(3, 15) → (4, 0)` | idem | idem | cœur (XP remise à zéro) | Comptée comme un gain | `400 → 500` | Élevée (test) |
| 7 | Pause (aucun tick) puis reprise | `main.rs` (condition `panel_shown.is_none() && !…)` | idem | idem | Valeur figée, puis décroissance continue | `a00` non modifié sans tick ; reprise à `paused − 50` | Élevée (test) |
| 8 | Gain survenu pendant le gel | idem | idem | idem | Fondu déclenché à la reprise | `a00 = 500` | Élevée (test) |
| 9 | Maximum (progression figée, niveau 147) | idem | `ProgressFlash::tick`, `xp_geometry` | idem | Aucun fondu parasite, nom visible, remplissage complet | `a00 = −500`, nom 255 ; `fill.w = tronc(200)`, 100 % | Élevée (test) |
| 10 | Delta `−1`, `NaN`, `+∞` | idem | `ProgressFlash::tick` | delta injecté | Négatif/NaN : aucun progrès ; infini : fondu terminé | `−500`, `500`, `−500` | Élevée (test) |
| 11 | 4 tailles utiles, ratios 0 / 0,379 / 1 | `draw_hud` §2 | `xp_geometry` | Layout décodé | Remplissage dans la zone, % ≤ 100, stylo dans la zone | Conforme (938×522, 1168×730, 1280×720, 1024×768) | Élevée (test) |

## Fichiers modifiés

- `crates/reborn-app/src/ui_hud.rs` : `FLASH_DECAY_PER_SECOND`,
  `FLASH_DURATION_S`, commentaires de `ProgressFlash::tick` (pas supposé,
  deltas dégénérés, visibilité `pub(super)` du type), test
  `progress_flash_handles_two_gains_level_up_pause_and_maximum`.
- `docs/progress/ui-hud07.md` : cette note.

## Commandes réellement exécutées

- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_hud::tests::progress_flash`
  → `2 passed; 0 failed` (test existant + nouveau).
- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_hud::tests`
  → `27 passed; 0 failed`.
- Vérifications de remise (`cargo test --locked -p reborn-app`, `./dev agent check`,
  `./dev agent finish`) : voir la remise finale.

## Limites

- **Durée non prouvée** : `FLASH_DECAY_PER_SECOND = 1000` reste une hypothèse
  (SRC04, RG1) ; le test fige les bornes et la forme du fondu, pas la valeur
  native de `UI[cc0]`.
- Les déclencheurs réels du fondu (quel événement incrémente `UI[cc0]` ou
  remet `UI[a00]` à 500) ne sont pas démontrés ; le client retient
  « toute augmentation de `(niveau, xp)` » (convention documentée, confiance
  moyenne sur la conformité native).
- Aucun rendu pixel : la jauge et le nom sont testés par leurs valeurs
  (`a00`, alphas, géométrie), pas à l'écran.
- L'origine du temps reste `get_frame_time()` dans `main.rs` (non modifiable
  ici) ; seule la consommation du delta est testée avec une horloge injectée.
- La pause du **village** (`paused`, visionneuse) n'entre pas dans le fondu du
  HUD : elle n'est pas concernée.

## Branchement `main.rs`

Aucun requis : `ProgressFlash::tick(&mut HudState, (u32, u64), f32)` garde sa
signature ; le site d'appel `main.rs` l. 5794 est inchangé. Les constantes
`FLASH_DECAY_PER_SECOND` / `FLASH_DURATION_S` sont `pub(super)` si le client
doit un jour documenter la temporisation.

## Prochain contrôle

HUD10 (états du HUD et fenêtres) : vérifier qu'un gain survenu pendant un
panneau ouvert produit bien un fondu unique à la fermeture, et que deux gains
rapprochés (achat puis quête) ne cumulent pas deux fondus, dans un profil
isolé avec cache local.
