# ANI01 — Horloge et durée des poses

Remise du 28 décembre 2026, branche `agent/ui-ani01`, base
`62bc507f22455d282af214f787a6607585501c91` (SRC07 intégrée, commit `e1728f1`).
Aucun projet Ghidra ouvert, aucune capture ni comparaison d'image, aucun cache
local ouvert. Les tests utilisent des tables BSPRITE synthétiques.

## Décisions et méthode

- Audit de `Timeline::new` et `Timeline::sample` (`crates/reborn-core/src/anim.rs`)
  contre [32 — Du temps injecté à la pose BSPRITE](../../../research/32-rendu-animations.md)
  et [37 — Composition d'un écran](../../../research/37-reborn-render.md).
- Aucun défaut de comportement n'a été établi dans `anim.rs` : l'échantillonnage
  est une fonction pure de `elapsed_ms` et `plays`, donc déjà indépendant de la
  cadence. Aucune logique de pose n'a été modifiée ; seul le contrat de
  `sample` est documenté (intervalles semi-ouverts, indépendance de cadence,
  marquage `finished` à `plays * cycle_ms`).
- Cinq tests de régression ont été ajoutés dans un module `#[cfg(test)] mod tests`
  interne à `anim.rs`, sans toucher `crates/reborn-core/tests/anim.rs` ni aucun
  autre chemin. Ils couvrent : mêmes instants simulés à 30, 60 et 120 i/s,
  frontières exactes de boucle et de fin, répétitions 0/1/2, horloge injectée et
  reprise, durée nulle et plages invalides.
- Les anomalies d'horloge relevées par SRC07 (constantes `main.rs`, double
  horloge de la visionneuse, pause du village) restent hors périmètre et sont
  transmises à l'intégrateur ci-dessous avec fonction, signature, site d'appel
  et test attendu.

## Fichiers

- `crates/reborn-core/src/anim.rs` — commentaire de `sample` précisé ; module de
  tests `anim::tests` ajouté (5 tests). Aucun autre changement de code.
- `docs/progress/ui-ani01.md` — cette note.

## Constats

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| 1 | Mêmes instants simulés (0..=198 ms + bornes ±1) à 30, 60 et 120 i/s, `plays = 2`, tick 33 | `reborn_render::compose` → `Timeline::sample` ; test `identical_instants_match_at_30_60_and_120_fps` | `Timeline::new`, `Timeline::sample`, `Pose::placement` | table `AFrame` synthétique (durées 2 et 1 ticks) | même rang, index de pose, `finished`, transformation et flags à chaque instant partagé | identique aux 3 cadences ; `rank/frame/finished/origine/flags` = `(0, Some(511), false, [13,26], 4)`, `(1, None, false, [5,11], 3)` | Élevée (test) |
| 2 | Frontières exactes de boucle : 65, 66, 98, 99, 164, 165, 197, 198, 199, 296, 297 ms | test `plays_count_cycles_and_hold_the_last_pose` | `Timeline::sample` | somme des durées × tick = 99 ms | à 99 ms : rang 0 du cycle suivant ; à `plays × 99` : dernier rang marqué `finished` | table exacte pour `plays = 0`, `1`, `2` ; `u64::MAX` saturé sur le dernier rang tenu | Élevée, cohérent 0x8569e8 (recherche 32) |
| 3 | Changements de pose (événements observables = changement de rang ou de `finished`) | test `loop_and_end_events_never_precede_the_exact_boundary` | `Timeline::sample` | bornes 66, 99, 165, 198 ms | aucune bascule avant la frontière, détection sur la première image à ou après elle | 4 bascules aux 3 cadences ; pour chaque cadence `ms >= borne` et image précédente `< borne` | Élevée (test) |
| 4 | Horloge injectée par deltas fixes (16, 17, 33, 33, 33, 33, 7, 50 ms) et redémarrage | test `injected_clock_and_restart_are_reproducible` | `Timeline::new`, `Timeline::sample` | horloge synthétique, aucun minuteur machine | pose identique à temps total égal et après reconstruction de `Timeline` | pose et placement identiques ; cible absente (`None`) consomme bien 33 ms | Élevée (test) |
| 5 | Durée nulle (1re, 2e ou les deux poses), tick 0, plage vide, début `i16` négatif, plage hors table, `aframe_count` 257 | test `zero_duration_and_invalid_ranges_are_refused` | `Timeline::new` | `Anim` et `AFrame` synthétiques | refus `None` ; octet bas du compte conservé ; début signé borné | `None` dans tous les cas invalides ; `Some(3)`/`Some(99)` pour tick 1/33 ; `Some(66)` pour `aframe_count = 257` | Élevée sur le code ; moyenne sur la généralité (zéro durée absente des 148 fichiers locaux, recherche 32) |
| 6 | Bornage `first_aframe` signé / `aframe_count` u8 | `reborn_render::compose` → `Timeline::new` | `Timeline::new` | `Anim` du BSPRITE | stabilité pour toutes les valeurs | inchangé par ce lot ; déjà couvert par `tests/anim.rs::native_count_and_invalid_inputs` | Élevée sur le code (SRC03 F5) |

## Commandes réellement exécutées

| Commande | Résultat |
|---|---|
| `git status --short`, `git rev-parse HEAD`, `git status -sb` | arbre propre, `62bc507f22455d282af214f787a6607585501c91`, branche `agent/ui-ani01` |
| `./dev agent conflicts --mine` | `0 shared path(s)` |
| `bash tools/agent.sh env cargo test --locked -p reborn-core` (avant) | 81 + 4 + 8 tests, 0 échec |
| `bash tools/agent.sh env cargo test --locked -p reborn-core --lib anim::tests` | 5 passed ; 0 failed |
| `bash tools/agent.sh env cargo test --locked -p reborn-core` (après) | 86 lib + 4 `tests/anim.rs` + 8 `tests/village.rs`, 0 échec |
| `bash tools/agent.sh env cargo clippy --locked -p reborn-core --all-targets` | 0 avertissement sur `anim.rs` (11 avertissements préexistants ailleurs) |
| `cargo fmt -p reborn-core -- --check` | `anim.rs` conforme ; `lib.rs`, `quests.rs`, `vip.rs` non conformes sur la base, restaurés intacts |
| `./dev agent check` | 143 tests Python OK, clippy/build OK |

Aucun `./dev build` ni `./dev smoke` : le périmètre est `reborn-core`, sans
modification du client.

## Branchement attendu côté intégrateur (`main.rs`, hors périmètre)

Signatures disponibles et stables :

- `reborn_core::anim::Timeline::new(anim: Anim, table: &[AFrame], frame_count: usize, tick_ms: u32) -> Option<Timeline<'_>>`
- `reborn_core::anim::Timeline::sample(&self, elapsed_ms: u64, plays: u32) -> Pose`
- `reborn_core::anim::DEFAULT_TICK_MS: u32 = 33`

1. **Double horloge de la visionneuse** — site `main.rs:6254-6330`. Supprimer la
   boucle manuelle `time / 30.0` et le calcul de `cur_frame`/`coff`, puis appeler
   `Timeline::new(anim, &h.aframes, h.frames.len(), SPRITE_TICK_MS)` et
   `sample((anim_clock * 1000.0) as u64, 0)`. Test attendu, dans
   `reborn-core` ou `reborn-render` : pour `anim_clock = sum(time) * 0.033` exact,
   le rang retourné est 0 du cycle suivant (frontière semi-ouverte), identique à
   `tests/anim.rs::boundaries_repeats_and_resume`.
2. **Pause du village** — site `main.rs:5244-5248`, `anim_ms = if paused { 0 } else { ... }`.
   Remplacer par un gel : conserver `paused_at_ms` au début de la pause et
   `paused_total_ms` à la reprise ; `anim_ms = if paused { paused_at_ms } else { now_ms - paused_total_ms }`.
   Test attendu : `Timeline::sample` avec le même `anim_ms` avant et après la
   pause rend une `Pose` égale (`rank`, `frame`, `finished`, `placement`), et la
   reprise conserve la phase absolue.
3. **Tick du village** — site `main.rs:158`, `:2970`, `:5276` (`WORLD_TICK_MS = 1`).
   Aligner sur `DEFAULT_TICK_MS` (33), multiplicateur du constructeur natif
   0x8563cc (recherche 32), si le propriétaire du client accepte l'unité ms.
   Test attendu : pour une même `Anim`, `Timeline::new(..., 33).cycle_ms()` vaut
   33 × `cycle_ms()` à tick 1, et la pose du village coïncide avec celle de la
   visionneuse au même instant.

Aucun autre appelant n'existe : le fond titre (`main.rs:2966`) et les vignettes
de boutique (`ui_shop.rs:1347`) passent `elapsed_ms: 0`, ce qui reste un choix de
pose d'aperçu documenté par SRC07 (FAU04).

## Limites et points ouverts

- L'unité réelle de `AFrame.time` et le « taux d'écran » natif ne sont pas
  établis : la valeur 33 est sourcée comme multiplicateur du lecteur, pas comme
  une cadence. Confiance moyenne, laissée ouverte.
- `Timeline::new` refuse toute animation contenant une durée nulle (modèle
  documenté : rejet pour éviter les boucles sans progrès). Le lecteur natif
  trace et remet animation/rang à zéro pour une durée initiale nulle
  (0x856a1c–34, recherche 32). Aucun cas dans les 148 fichiers locaux. Le point
  reste ouvert pour un éventuel repli côté client ; aucun changement de ce lot.
- `anim.rs` n'émet aucun événement dédié ; les seuls observables sont `rank`,
  `frame` et `finished`. Aucune preuve d'un rappel d'événement natif : non
  modélisé.
- Le débordement du compteur de temps signé du client n'est pas simulé
  (choix R1) ; `u64::MAX` est couvert par saturation.
- Les tests prouvent le comportement du module, pas l'identité visuelle des
  poses ni la cadence d'affichage réelle de l'appareil.

## Prochain contrôle

- Intégrateur : brancher les points 1 à 3 ci-dessus dans `main.rs`, puis
  comparer en visionneuse la pose HUD et la pose dessinée à la frontière exacte,
  et vérifier le gel/reprise de la pause du village sans cache propriétaire.
- Coordinateur : exécuter `./dev agent integrate ui-ani01 <SHA>` après revue,
  puis reporter dans `PROGRESS.md` et débloquer ANI02.
