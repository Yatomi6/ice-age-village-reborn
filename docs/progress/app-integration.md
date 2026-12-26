# U1 — Intégration app : façade de jeu, collections et mini-jeux

Branche `agent/app-integration`, base `45a0d08`. Date : 26 décembre 2026.
Périmètre modifié : `crates/reborn-app/src/main.rs`,
`docs/progress/app-integration.md`.

## Résultat

- **Façade G2 (`reborn-core::game::Session`)** :
  - Construction des cinq blocs canoniques à partir des fichiers originaux
    (`IceAgeMap`, `IceAgeQuestStatuses`, `IceAgeBreeding`, `IceAgeCollections`,
    `IceAgeNewAchievements`), déchiffrés XOR32 puis réencodés par les parseurs
    de `reborn-formats` (`SaveFile`, `parse_quests`/`encode_quests`,
    `Nursery::from_plaintext`, `CollectionLog::from_plaintext`,
    `AchievementLog::from_plaintext`). Fichiers absents → blocs canoniques
    par défaut (carte `start.data` translatée, nurserie 3 slots avec slot 0
    libre, collections/succès depuis les tables).
  - `Initial` construit depuis les données décodées : marché `21_002`
    (`parse_market_prices`, format court), remises `21_000`
    (`parse_indexed_floats`), `Vip::default()` (niveau VIP non décodé),
    pourcentage de solde global 100 % (`FUN_00668864`, confiance haute),
    inventaire optionnel `IceAgeInventory` (`parse_inventory_save`), grille
    et `Site` par objet dans l'ordre de la carte (empreintes `21_001`
    `width`/`height`, occupation 0x02, grille ≥ 98×98 + marge 16), soldes /
    niveau / XP issus du profil et du sidecar de progression local, seuils
    `21_011` (`parse_levels`/`level_steps`).
  - `Session::load` remplace l'ancien `Game` legacy dans la boucle de jeu :
    `tick(now_ms)` par frame, `collect(i, Stage::Base)` (quêtes et
    récompenses gérées par le cœur), `buy_and_place` avec `Placement`
    (prix effectif du marché E3 via `quote`/`balance`, plus de correction
    manuelle d'écart), `sell(i)`. La liste de boutique et les prix affichés
    utilisent `Simulation::quote`.
  - **Sauvegarde/reprise** : `persist_snapshot` appelle `Session::snapshot()`
    et écrit les cinq blocs originaux (XOR32), `IceAgePlayerVO` (patch
    niveau/XP/glands), le sidecar de progression (soldes/XP/tâches non
    contenus dans les blocs) et commit atomique via `transaction::Batch`.
- **Collections et succès** : les écrans `O`/`K` lisent
  `Session::collections()` / `Session::achievements()` ; les placements
  déclenchent `Session::collection_event` (animaux : `template_flag = 0`,
  stade de base 1 ; autres éléments : drapeau non nul → slot complété,
  monde `Ice`), les récompenses sont créditées par le cœur et les
  notifications SNS sont vidées et journalisées.
- **Mini-jeux W1** : nouvel écran `M` (superposé, sans quitter le village)
  pour Kung Fu Scrat et Sid's Egg Rescue via `Session::start_run/play/
  finish_run`. Niveaux de déblocage lus dans `21_018`
  (`parse_unlock_rules`, `research/28` §5.1, confiance haute), records et
  parties via `Session::progress`. Mode entraînement (`PlayMode::Practice`)
  et `RewardScale::default()` (aucun barème chiffré décodé, W1 refuse les
  paiements devinés). Entrées : Espace (vagues/frapper/bulle), X (manquer),
  Bas (plonger), P (pause), Entrée (résultats), Échap (fermer).
- Les flèches déplacent désormais un curseur de placement (la façade
  n'expose pas de déplacement d'objet) ; le clic place au curseur/à la case
  cliquée.

## Provenance et confiance des valeurs

- Niveaux de mini-jeux `21_018` : `research/28` §5.1, confiance haute.
- Empreintes `21_001` `width`/`height` : champs décodés, confiance moyenne
  sur l'usage comme tuiles de grille ; défaut 1×1 pour `panorama`/`land_lock`
  absents de la table.
- Occupation de grille `0x02` et grille 98×98 : `research/26`, confiance
  haute sur les bits, moyenne sur le marquage des objets existants.
- Solde global 100 % : `FUN_00668864`, `research/33` §1.2, confiance haute.
- Événements de collection : `research/31`, correspondance
  type d'élément → `template_flag` de confiance moyenne ; stade animal non
  décodé (valeur 1 retenue).
- Traduction des coordonnées `start.data` → grille : non décodée
  (`research/26`), translation en coordonnées minimales pour un nouveau
  profil, confiance basse.
- Aucune valeur de gameplay chiffrée propre aux mini-jeux (barèmes, réglages
  distants) n'est inventée.

## Vérifications exécutées

```bash
bash tools/agent.sh env cargo test --workspace
./dev agent check
```

- `cargo test -p reborn-app` : 14 tests (5 nouveaux : parseur `21_018`,
  nurserie par défaut, grille/sites + placement + événements de collection,
  aller-retour des cinq blocs dans les formats originaux ; aucun cache
  utilisateur requis).
- `cargo test --workspace` : oui, 0 échec (1 test ignoré préexistant
  `save_captures::original_files`).
- `./dev agent check` : build, tests, Clippy (avertissements préexistants et
  2 nouveaux mineurs : `&help` et boucle d'index boutique) et 30 tests Python
  OK.
- Lancement réel hors dépôt :
  - profil neuf `/tmp/u1-save/IceAgeMap` : journal
    `minigame unlocks 21_018: kung_fu=3 sid=30 dino=25/35`,
    `game session loaded: 759 objects, level 1 (500 coins, 0 acorns),
    1320 quests, active=Some("Decoration1")`,
    `collections: 32 defs, 0 complete; achievements: 0/37 unlocked`,
    60 frames à 144 FPS, code 0.
  - copie de la sauvegarde locale (`/tmp/u1-real/`, lecture seule) :
    `game session loaded: 456 objects, level 15 (500 coins, 20 acorns),
    1320 quests, active=Some("Breeding1")`, 30 frames, code 0.

## Limites

- Aucune capture d'écran produite (fenêtre non ouverte dans cette session) :
  vérifier visuellement `M` (menu mini-jeux), `O`/`K`, le curseur de
  placement et le HUD.
- La touche de sauvegarde `S` n'a pas été exercée en fenêtre ; l'écriture des
  cinq blocs dans leurs formats XTEA d'origine est couverte par le test
  unitaire `staged_save_blocks_decode_in_original_formats`, le sidecar par
  les tests existants de `progress`.
- Les soldes/niveau/XP restent dans le sidecar local (G2 ne les encode pas
  dans les blocs opaques) ; sans sidecar ils retombent aux valeurs du profil.
- Pas d'API de déplacement d'objet dans la façade : les flèches déplacent un
  curseur de placement.
- `IceAgeInventory` non présent dans les profils testés ; le stock n'est pas
  exercé (`place_from_stock`/`store` non branchés).
- Feuilles `O`/`K`/`M` : libellés de diagnostic français codés en dur
  (mêmes limites que Q2/D2).

## Prochaine vérification

Lancer `./dev` sur un profil isolé, placer un animal, vérifier collection et
succès, jouer une partie de mini-jeu, sauvegarder avec `S`, relancer et
contrôler la reprise (objets, niveau, soldes, quêtes, records).
