# N2 — Modèle audio déterministe

- **Base** : branche `agent/audio-core`, base du worktree au démarrage.
- **Périmètre** : `reborn-core::audio`, déclaration du module et tests unitaires
  synthétiques. Aucun lecteur, rendu, asset ou dépendance ajoutés.
- **Résultat** : modèle commandé par `now_ms`, contexte de scène, état de lecture
  fourni par l'appelant et tirages aléatoires injectés. Il représente l'attente
  de la musique de carte (`m_map`), la reprise des pistes en pause, les nappes
  tundra/Dino World, les événements d'ambiance périodiques, les transitions
  `m_title`/Kung Fu Scrat/Sid Diving et plusieurs événements/SFX documentés.
  Les banques et leurs limites/priorités sont exposées en métadonnées extraites
  du `soundpack`; leur exécution reste au lecteur.
- **Sources et confiance** : règles et labels recoupés dans
  `research/34-audio-jeu.md` (adresses Ghidra, XML `soundpack`, manifeste local).
  Les intervalles 5–15 s, 20–30 s, la cadence d'une seconde, les fades 0/200/300
  ms, les événements déclarés et les règles de banque sont confiance élevée.
  L'identité d'écran de l'état `0x22` est confiance moyenne. Le modèle exige que
  le client fournisse les tirages aléatoires et les sept flags internes
  agrégés en `blocked`; il ne reproduit donc pas leur générateur ni leur détail.
- **Limites** : pas de lecture réelle, de durée des sons, de crossfade tundra
  (échelle `DAT_01658630` non confirmée), de sélection des pistes candidates par
  le lecteur, ni d'inférence sur les contextes non identifiés (`m_storytelling`,
  victoire de Sid Diving). Les stops et transitions explicites doivent être
  invoqués par le client quand il observe le contexte correspondant.
- **Fichiers** : `crates/reborn-core/src/audio.rs`,
  `crates/reborn-core/src/lib.rs`, cette note.
- **Commandes/tests exécutés** :
  - `bash tools/agent.sh env cargo fmt -p reborn-core`
  - `bash tools/agent.sh env cargo test --locked -p reborn-core` — 59 tests unitaires,
    4 tests `anim`, 8 tests `village`, doc-tests : succès.
  - `./dev agent check` — succès.
