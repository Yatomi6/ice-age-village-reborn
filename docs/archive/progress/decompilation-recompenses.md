# C4 — Barèmes de récompense mini-jeux, Dino World et loterie

## Résultat

- Vérification statique en lecture seule de `libiceage.so` dans
  `/tmp/ghidra_proj` (`Info.java` : `imageBase=00100000`) et des tables du
  cache local (lecture seule). Aucun asset ni contenu propriétaire n'est
  ajouté au dépôt.
- **Conclusion principale** : aucun barème de récompense chiffré n'est présent
  dans le client pour Kung Fu Scrat, Sid's Egg Rescue, Dino World ou la
  loterie/chasse au trésor.
  - Kung Fu Scrat : l'état de fin (`FUN_006a3608`, états 3/4) ne fait que
    record/quête 26/classement `0xc`/analytics ; les valeurs viennent des
    maps distantes lues par `FUN_004929b8` → `FUN_0067cd78`. Jackpot
    **6000 ms** confirmé (littéral `this+0xb3c = 6000`), tirage de palier
    `rand%5+10` / `rand%5+5` précisé.
  - Plongée / chasse au trésor : `FUN_006db16c` et `FUN_006dc558` affichent
    `Lottery_TreasureHunt_Reward_Title` ; `FUN_006e0264` ne crédite aucune
    devise. Les noms de champs `.rodata` `DivingObjectPrize` /
    `DivingObjectPrizePool` / `DivingObjectSid` indiquent une configuration
    LiveOps serveur.
  - Loterie / roue : configuration LiveOps JSON parsée par `FUN_00893864`,
    `FUN_00893b48`, `FUN_008a6f5c`, `FUN_008a7518` (`LotteryType`,
    `LotteryTieredPrizeSet`, `LotteryCurrencyTier`, `LotteryPrizeWeight/Amount`,
    `LotteryCurrencyCostPerSpin`, etc.) ; `LiveOpLotteryEventUnitTest.xml`
    (`FUN_008ae348`) est un support de test. `IceAgeLotteryData`
    (`FUN_004b6b34`/`FUN_004b79d0`, XTEA `0x7fa1e9`) ne contient que l'état.
  - Table `21_020` : schéma `str, u32, str, str` confirmé par
    `FUN_008360f8` / `FUN_006cce70` / `FUN_006cc3c4`, chargée par
    `FUN_004c3ed8` → `FUN_006cc9a0` (index `0x14`) ; entrée observée
    `"Ice Age Adventures"`, `364`, `"EPIC"`, `"EPCI"`. Rôle non établi, pas
    une table de récompense.
  - Table `21_018` : reconfirmée (niveaux seuls, aucune colonne de récompense).
- Documentation : `research/54-recompenses-minijeux.md` (nouvelle) et
  compléments C4 dans `research/28-mini-jeux-dino.md` §10. Chaque valeur porte
  sa provenance (fonction/adresse Ghidra ou table) et son niveau de confiance.
- Code : commentaires de provenance mis à jour dans
  `reborn_formats::tables_extra` et test synthétique
  `parses_21_018_unlock_level_and_21_020_structured_fields`. Les parseurs
  `21_018`/`21_020` existants couvraient déjà les schémas ; aucune valeur de
  gameplay n'est codée en dur.

## Fichiers

- `research/54-recompenses-minijeux.md`
- `research/28-mini-jeux-dino.md`
- `crates/reborn-formats/src/tables_extra.rs`
- `docs/progress/decompilation-recompenses.md`

## Commandes

```bash
bash tools/agent.sh env /home/yatomi/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless \
  /tmp/ghidra_proj iav -process libiceage.so -readOnly -noanalysis \
  -scriptPath tools/ghidra -postScript Info.java
# FindStr.java, DecompAt.java, NearFn.java, DecompXrefs.java sur les
# fonctions et chaînes citées dans research/54.
bash tools/agent.sh env cargo test -p reborn-formats --locked
bash tools/agent.sh env ./dev agent check
```

## Tests

- `bash tools/agent.sh env cargo test -p reborn-formats --locked` — OK :
  66 tests unitaires et 1 ignoré (`verifies_local_cached_tables...` filtré),
  puis 2 tests `save_captures` (1 ignoré) et 6 tests `save_robustness` OK.
- `bash tools/agent.sh env ./dev agent check` — OK (code de sortie 0) :
  build, tests et Clippy ; 3 avertissements Clippy préexistants dans
  `crates/reborn-app/src/main.rs` (hors périmètre), 53 tests Python OK.
- `rustfmt --edition 2021 --check crates/reborn-formats/src/tables_extra.rs` —
  OK.
- `./dev agent conflicts --mine` — 0 chemin partagé.

## Limites

- Le bloc UI fusionné (`0x45e820..0x4de9fc` ELF) n'est pas décompilable en
  lecture seule : l'écran de résultat et le crédit final des récompenses ne
  sont pas suivis instruction par instruction.
- Aucun profil de réglages distant ni JSON LiveOps réel n'est disponible dans
  l'APK : aucun montant concret ne peut être extrait sans capture réseau ou
  archive serveur.
- Rôle de `21_020` et partage exact entre Sid's Egg Rescue et la chasse au
  trésor non établis.
- Aucun test en jeu ni capture d'émulateur.
