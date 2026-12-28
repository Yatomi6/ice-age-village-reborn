# Note de tâche N1 — `agent/audio-jeu`

- **Branche** : `agent/audio-jeu`
- **Périmètre** : analyse lecture seule de `libiceage.so` (Ghidra headless sur
  copie privée `/home/yatomi/tmp/ghidra_proj_n1b`), `soundpack` XML (APK/AMZ),
  `soundsInfo.dat` et `~/iav-cache/audio/manifest.tsv`.
- **Fichiers modifiés/créés** :
  - `research/34-audio-jeu.md` (nouveau)
  - `research/13-audio.md` (complété : décodage `soundsInfo.dat`, renvoi vers `34-audio-jeu.md`)
  - `docs/progress/audio-jeu.md` (cette note)

## Résultats principaux

1. **Gestionnaire audio (`DAT_019af7a8`)** : API `FUN_0074171c`..`FUN_00742a10`
   documentée (Play, PlayIfNotPlaying, Stop avec fondu `ms / 1000.0`, Pause,
   Resume, SetVolume, GetState, SetGroupVolume, IsMusicEnabled).
   Correction de `30-interface-1to1.md` : `FUN_00741c44` est un `Stop` avec fondu
   en millisecondes (pas une lecture temporisée).
2. **`soundsInfo.dat` décodé** : `u16_be count=102`, puis `(u8 len, name, u8[3] flags)` ;
   `(2, 2, 3)` pour les 14 musiques, `(1, 2, 3)` pour les 88 SFX.
3. **`soundpack` XML** : 15 `<group>`, 9 `<bank>` (`maxplaybacks`, `priority`,
   `behaviour`), 14 `<event>` aléatoires documentés. Identiques entre APK et AMZ
   (int vs float uniquement).
4. **Musiques & ambiances** : rotation `m_map_1..8` (délai 5–15 s, anomalie
   originale d'absence de `return` sur `m_map_4`), nappes `sfx_amb_tundra_close/far`
   (crossfade par zoom) et `sfx_amb_dino_world`, ambiances ponctuelles
   `env_p_amb_{dino,mammoth,sloth}` (20–30 s), arrêt musiques (`fade=300 ms`) et
   ambiances (`fade=200 ms`), musiques et SFX Kung Fu Scrat / Sid Diving / Loterie /
   Nurserie / Geyser / Tunnel de glace / VIP / Événement communautaire.
5. **Écarts XML / ZIP / binaire** :
   - `sfx_roulette_tick .mpc` (espace final dans le XML) vs `sfx_roulette_tick.mpc` (ZIP).
   - `m_lose.mpc` déclaré sous deux labels (`sfx_lose` et `m_lose`) → seul `sfx_lose`
     est dans `manifest.tsv`.
   - `m_minigame_water.vxn` (`VoxN 0.0.1`) dans `audio/extra/`.
   - `sfx_scrat_run_07`, `sfx_shop_object_buy`, `sfx_shop_object_locked` présents
     dans `libiceage.so` mais absents des packs locaux.
6. Les références aux WAV, banques, boucles, groupes et bus ont été recoupées
   avec les 381 enregistrements de `~/iav-cache/audio/manifest.tsv` ; le cache
   est resté en lecture seule. Le manifeste contient une banque vide.

## Commandes exécutées

- `mkdir -p /home/yatomi/tmp && cp -a /tmp/ghidra_proj /home/yatomi/tmp/ghidra_proj_n1b`
- `bash tools/agent.sh env /home/yatomi/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless /home/yatomi/tmp/ghidra_proj_n1b iav -process libiceage.so -noanalysis -readOnly -scriptPath tools/ghidra -postScript Info.java` (base constatée `0x100000`)
- Même commande `analyzeHeadless` avec `-postScript DecompAt.java <adresses>` pour les fonctions `0x641148`, `0x64174c`, `0x4bf960`, `0x4dfb14`, `0x4dfbcc`, `0x741ed0`, `0x741c44`, `0x7422e8`, `0x6a171c`, `0x6a2924`, `0x6a2bfc`, `0x6a3608`, `0x6db16c`, `0x6de600`, `0x7217d4`, `0x681ed0`, `0x4bcc38`, `0x523e30`, `0x5e0850`, `0x5f4b2c`, `0x53a504`, `0x7417fc` et `0x742a10`.
- Même commande avec `-postScript FindStr.java -d -n20 m_title m_storytelling m_earthquake_loop m_minigame_kungfu_fight_intro`.
- Python en lecture seule : parsing de `soundsInfo.dat` (102/102 entrées,
  0 octet restant, flags `(2,2,3)` ×14 et `(1,2,3)` ×88) et comptage de
  `manifest.tsv`/WAV (381 entrées/WAV uniques).

## Vérifications

- `./dev agent check` : réussi (build, tests Rust, Clippy et 24 tests Python
  d'infrastructure ; un test Rust ignoré). Le contrôle signale des warnings
  Clippy et Cargo préexistants, sans échec.

## Limites

- `m_storytelling` (`0x4afe94..0x4afef4`), `sfx_earthquake_loop` (`0x6f477c/0x6f481c`)
  et `sfx_shop_object_buy` (`0x488d40`) n'ont pas été désassemblés (hors découpage
  de fonction automatique Ghidra).
- `m_minigame_water.vxn` (format `VoxN 0.0.1`) reste à décoder.
- Le clamp `DAT_01658630 = 100.0f` sur le crossfade `tundra_close/far` reste à
  vérifier dans `FUN_00ef5454` / en exécution.
- Les SFX individuels de `21_001.bin` (`ElementDef::a0`, XOR32) ne sont pas
  recoupés dans ce lot.

## Prochaine action

Intégrer ce lot documentaire dans `main` ; optionnellement ouvrir un lot ultérieur
pour brancher les règles audio dans `reborn-app` / `tools/audio_extract.py`.
