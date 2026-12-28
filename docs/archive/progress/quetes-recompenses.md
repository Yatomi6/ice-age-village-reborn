# Q1 — Quêtes : `state`, `reward_a/b/c`, 52 `TaskKinds`

## Résultat

- Décompilation Ghidra en lecture seule (`analyzeHeadless -readOnly`, projet
  `/tmp/ghidra_proj`, `libiceage.so`) :
  - `FUN_0087108c` : offsets `QuestDef` (`reward_a +0xf8`, `reward_b +0xfc`,
    `reward_c +0x100`).
  - `FUN_006cb96c` + `FUN_0049b184` / `FUN_0049b230` / `FUN_008085cc` /
    `FUN_00510318` : application des récompenses. `reward_a` = pièces
    (`Coin_Quest`), `reward_c` = XP (`XP_Game_Enhanced` + `XP_Quest`),
    `reward_b` = 2ᵉ monnaie (index portefeuille 1, 2 quêtes seulement).
  - `FUN_008367ac` / `FUN_00836274` : bloc d'état de 35 octets
    `IceAgeQuestStatuses` (`raw[0..4]` activée, `raw[4..8]` terminée,
    progression 3 × u32, drapeaux 3 × u8, horodatage ms).
  - `FUN_006c6428` : groupes de progression des 52 `TaskKinds` (table complète
    dans `research/23-quest-rewards.md`).
- Documentation : `research/23-quest-rewards.md` créé ; `research/12-quests.md`
  corrigé (ancienne hypothèse `reward_a` XP / `reward_c` pièces inversée).
- Code : `QuestDef::{reward_coins,reward_xp,reward_currency}`,
  `TaskKind::from_u16` couvert 1..=52, `QuestLog` utilise les drapeaux
  `raw[0..4]` / `raw[4..8]` pour la quête active et la complétion.

## Commandes / tests

- `bash tools/agent.sh env cargo test --locked -p reborn-formats -p reborn-core`
  → 34 tests OK (dont `covers_all_52_task_kinds`, `picks_started_uncompleted_status`).
- `./dev agent check` → voir exécution ci-dessous.

## Limites / points à intégrer

- `crates/reborn-app/src/main.rs` (interdit pour Q1) applique encore
  `reward_a` en XP et `reward_c` en pièces : à corriger avec
  `reward_coins()` / `reward_xp()` lors de l'intégration.
- Nom exact de la 2ᵉ monnaie (`reward_b`) et libellé du drapeau « activée »
  non fournis par le code (documentés descriptivement, confiance moyenne).
- Kinds 24 et 45 absents de `21_004` ; comportement documenté depuis le switch.
- Projet Ghidra toujours dans `/tmp/ghidra_proj` (volatile).
