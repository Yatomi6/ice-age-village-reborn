# Feuille de route — Ice Age Village: Reborn (Rust, 1:1)

Objectif : **rejouer exactement le vrai jeu** — mêmes images, mêmes sons, mêmes polices, mêmes chiffres, mêmes écrans, mêmes sauvegardes — en Rust. Ordre des cibles : application Linux, puis APK Android.

Le code et les données de jeu sont écrits par nous ; les **assets originaux** (textures, sons, polices, textes, tables) sont chargés depuis un cache local alimenté par l'APK de l'utilisateur et ne sont **jamais** commités (dépôt privé).

## Stratégie au 26 décembre 2026

**Le prototype Linux est mis en pause.** Priorité : la **décompilation /
rétro-ingénierie** du jeu original pour garantir le 1:1 (aucune valeur inventée).
Chaque règle doit être sourcée (table `21_0xx`, fonction de `libiceage.so`, capture
de l'émulateur). Les cases ci-dessous concernent la validation complète.
Voir [PROGRESS.md](PROGRESS.md) et
[research/18-plan-decompilation-1to1.md](research/18-plan-decompilation-1to1.md).

## Phase 0 — Socle Rust
- [x] Dépôt rendu privé, décisions verrouillées
- [x] `crates/reborn-formats` : portage Rust vérifié (AuroraX, BSPRITE/ETC1, `.LANG`)
- [x] Installer la toolchain Rust et faire compiler `cargo build --workspace`
- [ ] Découper le workspace : `reborn-formats`, `reborn-import`, `reborn-core`, `reborn-render`, `reborn-app`
- [x] CLI `reborn-import` : import direct depuis l'APK possédé → cache local (I2)
- [x] Supprimer l'ancien prototype TypeScript (`game/`, `content/`)

## Phase 1 — Rétro-ingénierie des formats (en cours)
- [x] Inventaire de l'APK et classification des 231 chunks d'assets
- [x] Réassemblage des chunks découpés et extracteur AuroraX (71 archives → 741 blobs)
- [x] Décodage `.LANG` (16 langues, 13 784 entrées, catalogue animaux/habitats/quêtes/décors)
- [x] Décodage des textures ETC1+alpha → 78 PNG avec manifeste
- [x] **BSPRITE v5** : en-tête + tables de sous-images (modules/atlas, FModules, frames, bornes, AFrames, animations) — 207/207 blobs
- [ ] Définitions de sprites/animations (timelines, transitions, vitesses) et d'interface (positions, tailles)
- [x] **Bitmap fonts** originales (glyphes + métriques) — mapping glyphe → Unicode produit (F1 `tools/glyph_mapping.py`, F2 complété ; BSPRITE >1024 modules corrigé)
- [x] **Carte** : `iav_data.amz` extrait (`tile.data` = grille 11×22 de tuiles 0..4) — reste la correspondance tuile → texture
- [x] **Audio** : décoder les banques `.mpc` du soundpack (381 `.mpc` → WAV ; 212 référencés absents de l'APK)
- [ ] Clarifier la sentinelle FModule `255/0xC0` (hyperframes), les flags flip/rotation et la méta de queue
- [ ] Cartographier les 741 blobs → ressources du jeu (atlas, UI, cartes, tables, sons)

## Phase 2 — Données de jeu exactes (verrou « mêmes chiffres »)
- [x] Décrypter **« XOR32 »** → XTEA-ECB, clé `0x007FA1E9` (désassemblage de `libiceage.so`)
- [ ] Extraire toutes les tables : 325 animaux, 51 habitats, 294 décorations, 112 bâtiments fun, 1 472 quêtes, niveaux/XP, prix, timers, production, élevage, inventaire
- [x] Décoder le format de **sauvegarde original** `IceAgeMap` (XTEA) — lecture et écriture 1:1 (`research/11-save-format.md`) ; champs restants des fichiers `IceAge*` documentés (S1, `research/27-saves-fields.md`)
- [x] Décoder la sérialisation binaire des tables de l'archive `21` (animaux, quêtes, décorations…) — parseurs E1/E4 ; round-trip E5 en cours
- [ ] Recouper chaque table avec le jeu original (captures, sauvegardes, tests en émulateur)
- [ ] Convertisseur : tables originales → données de contenu du moteur Rust (avec provenance)

## Phase 3 — Moteur de jeu 1:1 (`reborn-core`)
- [x] Persistance locale du solde et des tâches de quête, avec tests de reprise
- [x] Seuils de niveau configurables, données réelles encore à valider
- [ ] Isolation 100 % déterministe (temps injecté), aucune dépendance au rendu
- [ ] Carte exacte, caméra, grille, placement, déplacement, collisions (règles de grille/placement décodées en V1 ; rendu/caméra à faire)
- [x] Économie exacte : pièces, glands, cœurs, XP, niveaux, déblocages, production hors ligne (E1/E3 dans `reborn-core::simulation`, Q2 dans l'app)
- [ ] Boutique exacte, inventaire, décorations, bâtiments fun et collecte (B2 décodé `reborn-formats::shop` ; intégration app à faire)
- [x] Animaux : adoption, familles mâle/femelle/bébé, nurserie, élevage, accélération (G1, A1, A2 ; `research/22-breeding.md`, `reborn-core::breeding`)
- [ ] Quêtes chaînées complètes avec dialogues des personnages (1 472 quêtes) — récompenses/états Q1, dialogues validés T2 ; intégration app à faire
- [x] Collections, succès, bonus quotidiens, événements datés (K1 décodé, T1 `reborn-core::collections`)
- [x] Mini-jeux originaux (Kung Fu Scrat, Sid's Egg Rescue) — décodés (M1) et modélisés (`reborn-core::minigames`, W1)
- [x] Dino World et missions associées — décodé (M1) et modélisé (`reborn-core::minigames`, W1)
- [x] Sauvegardes au format original + reprise hors ligne (format décodé, façade unifiée `reborn-core::game` G2)
- [ ] 16 langues `.LANG` (FR par défaut)

## Phase 4 — Client Linux (`reborn-render`, `reborn-app`)
- [x] Fenêtre et entrées souris/clavier
- [ ] Résolution de l’original
- [ ] Rendu avec les atlas et polices originaux, mêmes animations et timings
- [ ] UI identique : écrans, positions, transitions, sons
- [x] Audio original : `.mpc` décodés, règles N1 et modèle `reborn-core::audio` (N2) ; lecture en jeu à brancher
- [ ] Sauvegarde/chargement au format original

## Phase 4bis — Décompilation 1:1 (`libiceage.so`, priorité actuelle)
- [x] Projet Ghidra analysé (base `0x100000`), scripts `DecompAt`/`DecompXrefs`/`FindStr`/`NearFn`
- [x] Mapping entité → sprite, chargement des tables, parseurs de sauvegardes
- [x] Seuils d'XP (`21_011`) et prérequis de quêtes (`21_003`) décodés
- [x] Économie / progression : prix, production, déblocages, récompenses, VIP, accélérations (E1, B2 ; app Q2 ; simulation E3 en cours)
- [x] Élevage / familles / nurserie : format `IceAgeBreeding` décodé, parseur/encodeur + tests (G1, `research/22-breeding.md`) ; intégration moteur et validation sur capture occupée à faire
- [x] Sémantique complète des tâches `21_004` et récompenses/états de quêtes (Q1, `research/23-quest-rewards.md` ; 52 `TaskKinds`, `reward_a/b/c`, bloc d'état 35 octets)
- [x] Règles du village (grille, collisions, placement, occupation) — V1, `research/26-village-rules.md` + API `reborn-core`
- [x] UI 1:1 : mapping glyphe → Unicode et composition calques/texte/transitions (`reborn-render` R2, rendu app D2, intégration U1) ; branchement `reborn-render` dans l'app en cours (R3)
- [x] Tous les champs des sauvegardes `IceAge*` (S1 ; champs inconnus explicitement listés dans `research/27-saves-fields.md`)
- [ ] Animations/rendu exacts (R1 : `reborn-core::anim` ; rendu app D2 en cours), collections/succès/événements (K1, T1 en cours)
- [x] Mettre en place le harnais de comparaison (captures émulateur ; playthroughs restant à couvrir) — H1

## Phase 5 — Validation 1:1
- [x] Harnais de comparaison de captures (H1 : `tools/compare_captures.py`, seuils, verdict JSON, tests)
- [x] Scénarios de validation 1:1 et rapport de non-régression (H2 : `tools/playthrough_scenarios.py`)
- [ ] Comparaison pixel par pixel avec des captures de l'APK original (émulateur Android) — outillage H2 prêt, première campagne V3 faite (`research/36-campagne-captures.md`)
- [ ] Comparaison de playthrough : mêmes coûts, durées, récompenses, déblocages
- [ ] Lecture d'une sauvegarde originale dans Reborn, et inverse
- [ ] Tests automatisés du moteur sur chiffres exacts

## Phase 6 — Android
- [ ] Portage de `reborn-app` en APK Android (même moteur, même rendu) — squelette de packaging prêt (P2, `docs/android.md`) ; cross-compilation à tester
- [ ] Entrées tactiles, cycle de vie mobile, stockage local
- [x] Import des assets depuis l'APK possédé par l'utilisateur (CLI `reborn-import`, I2 ; packaging Android P2 prêt)

## Phase 7 — Plus tard
- [ ] Fonctions en ligne (amis, visites de villages, classements, événements serveur) — reportées
- [ ] Extensions de contenu au-delà de l'original
