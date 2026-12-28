# N4 — Intégration audio dans le client

Branche : `agent/audio-app`. Base : `2745c41` (intègre R3, attribue N4).
Date : 26 décembre 2026.

## Résultat

- `crates/reborn-app/src/main.rs` : remplacement de l'ancien `AudioBank`
  (lecture directe de labels) par `AudioEngine`, piloté par le modèle
  déterministe `reborn_core::audio` (N2) et les règles/table N1/N3.
  - **Chargement** : `<cache>/audio/manifest.tsv` (6 colonnes : label, wav,
    loop, bus, bank, group), WAV chargés via `macroquad::audio::load_sound`,
    index insensible à la casse (écarts de casse des tables `21_001`, N3).
    Événements aléatoires `<event label="…" value="a,b,…">` lus dans le
    `soundpack` XML embarqué dans `<cache>/amz/20.split_0001..0006`
    (recherche/34 §3, données locales hors dépôt).
  - **Musiques et ambiances** : `AudioModel::tick_village` est appelé chaque
    frame en mode village (état d'écran `0`, membre des `MAP_STATES` N1 ;
    `blocked = arcade_open` ; `dinosaurs_present` déduit des objets
    `ani_trex|ani_triceratops|ani_baryonyx|ani_pteranodon|ani_stegosaurus`,
    liste N1). Délais et tirage d'espèce fournis par un PRNG local
    (`Rng`, graine `REBORN_AUDIO_SEED` ou horloge). Le modèle produit les
    `Command` N2 (`Play`, `PlayIfNotPlaying`, `PlayEvent`, `Stop`, `Resume`)
    appliquées telles quelles : `m_map` (5–15 s), `sfx_amb_tundra_close/far`
    (1 s), `env_p_amb_*` (20–30 s, `loop=0`), arrêt `Stop` avec fondu.
  - **Écrans** : titre = état `0x22` (`PlayIfNotPlaying m_title`), sortie du
    menu = `0x0c` (`Stop m_title`, fondu 300 ms), via
    `AudioModel::screen_transition`.
  - **Mini-jeux** : `AudioModel::gameplay_transition` et
    `AudioModel::trigger_gameplay_sound` câblés sur les entrées du client :
    Kung Fu Scrat (intro, entrée en combat, coups punch/kick alternés,
    cri, raté, sortie), Sid's Egg Rescue (intro, NIS de fin, plongée
    sous-marine en boucle, compte à rebours, coups de nageoire, sortie).
    Sortie de carte : arrêt des 8 pistes `m_map` (`Stop(..., 300)`) et des
    nappes d'ambiance (`AudioModel::stop_village_ambience`, fondu 200 ms).
  - **Limites de banques** : `BANK_RULES` N2 appliquées (max_playbacks,
    `StealOldest` / `DoNothing`) ; banque issue de `Command::bank()` sinon
    de la colonne `bank` du manifeste.
  - **Volume et coupure** : volume maître (`-` / `=` par pas de 10 %),
    mute (`F8`), gains par famille (musique / ambiance / effets) dans
    l'engine, `REBORN_AUDIO_VOLUME` et `REBORN_AUDIO_MUTE` au démarrage.
    Volume effectif = base × gain famille × maître, appliqué aux instances
    actives via `set_sound_volume`. `REBORN_NO_AUDIO` désactive l'audio.
  - **Repli silencieux** : cache audio absent/illisible → `AudioEngine::load`
    renvoie `None`, toutes les commandes deviennent des no-op, aucun crash.
  - **Sons directs conservés** : sons d'entités `21_001` (`ElementDef::a0`)
    et sons UI du client passent par `play_label` (mêmes règles de banque,
    de volume et de mute).
- `crates/reborn-app/Cargo.toml` : inchangé (`reborn-core` déjà présent).
- Tests ajoutés (`mod audio_tests` dans `main.rs`) : parsing du manifeste
  6 colonnes, parsing des `<event>` du soundpack (label à espace final
  compris), correspondance noms de banques → `Bank`/`BANK_RULES`,
  déterminisme et bornes du PRNG, extraction du XML embarqué.

## Provenance et confiance

- Labels, boucles, banques, groupes : `manifest.tsv` local et soundpack XML
  (N1/N3), confiance élevée.
- Règles de déclenchement (délais, `MAP_STATES`, événements, fondus 300/200 ms,
  `IsMusicEnabled`) : `reborn_core::audio` (N2) et recherche/34, élevée.
- Correspondance état d'écran du client ↔ `0x22` / `0x0c` / `0` :
  convention cliente (seuls `0x22` et `0x0c` sont attestés N1) ;
  confiance moyenne.
- Mapping des entrées de mini-jeu vers `GameplaySound` / `GameplayTransition`
  (punch/kick alternés sur `Hit`, `ScratCryout` sur `Miss`, `DiveStroke`
  sur `Bubble`, `DiveCountdown` sur `Depth`) : interprétation cliente des
  tables N1, confiance moyenne.
- `AUDIO_BASE_VOLUME = 0.7` (volume maître par défaut), `AUDIO_ONESHOT_TTL_MS
  = 5 000` (suivi des one-shots pour les limites de banque) : valeurs
  clientes, pas N1 (confiance basse, sans effet sur les règles N1/N2).

## Commandes et vérifications

- `bash tools/agent.sh env cargo test --workspace --locked` : OK (tous les
  tests passent, dont 5 nouveaux tests audio).
- `./dev agent check` (guard, build, tests, clippy, tests infra) : voir
  résultat en fin de tâche.
- Vérification d'exécution avec le cache local réel (lecture seule, profil
  isolé, `REBORN_BENCH_FRAMES=120 REBORN_MODE=2`):
  `audio: 381 sons, 14 événements aléatoires, volume 0.70`, sortie propre.
- Repli silencieux vérifié avec un cache sans dossier `audio/` :
  `audio: cache audio absent ou illisible, repli silencieux`, sortie propre.
- `REBORN_NO_AUDIO=1` : désactivation propre, aucun chargement audio.

## Limites

- `macroquad::audio` n'offre ni pause/reprise ni fondu : `Resume` relance
  une piste absente, suivie comme `Playing` (jamais `Paused`), et les fondus
  sont approchés par une rampe `set_sound_volume` puis `stop_sound` à
  l'échéance.
- Les one-shots sont retirés du suivi après 5 s (durée inconnue côté
  macroquad) : les limites de banque portant sur des one-shots sont donc
  approximatives.
- Le client n'a pas d'écran Dino World : `World::Village` est utilisé ;
  `sfx_amb_dino_world` et `sfx_geyser` restent inactifs.
- Kung Fu Scrat ne distingue pas victoire/défaite (non décodé) : les pistes
  `m_minigame_kungfu_fight_win/loose` et `SidDiveLose` ne sont pas
  déclenchées par le client.
- Pas de déclencheurs client pour loterie, VIP, secousse d'œuf ni éléments
  d'environnement (`GameplaySound` reste disponible dans l'engine).
- Le test headless avec cache totalement vide n'a pas abouti dans
  l'environnement logiciel (blocage GL préexistant, indépendant de l'audio) ;
  le repli `None` a été validé avec un cache réel privé du dossier `audio/`.
- Aucun asset audio n'est versionné ; rien n'a été ajouté au dépôt hors
  `main.rs` et cette note.
