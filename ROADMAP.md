# Feuille de route — Ice Age Village: Reborn (Rust, 1:1)

Objectif : **rejouer exactement le vrai jeu** — mêmes images, mêmes sons, mêmes polices, mêmes chiffres, mêmes écrans, mêmes sauvegardes — en Rust. Ordre des cibles : application Linux, puis APK Android.

Le code et les données de jeu sont écrits par nous ; les **assets originaux** (textures, sons, polices, textes, tables) sont chargés depuis un cache local alimenté par l'APK de l'utilisateur et ne sont **jamais** commités (dépôt privé).

## Phase 0 — Socle Rust
- [x] Dépôt rendu privé, décisions verrouillées
- [x] `crates/reborn-formats` : portage Rust vérifié (AuroraX, BSPRITE/ETC1, `.LANG`)
- [x] Installer la toolchain Rust et faire compiler `cargo build --workspace`
- [ ] Découper le workspace : `reborn-formats`, `reborn-import`, `reborn-core`, `reborn-render`, `reborn-app`
- [x] CLI `reborn-import` : assets extraits → cache local (hors dépôt) : atlas PNG, index, tables déchiffrées, planches-contact
- [x] Supprimer l'ancien prototype TypeScript (`game/`, `content/`)

## Phase 1 — Rétro-ingénierie des formats (en cours)
- [x] Inventaire de l'APK et classification des 231 chunks d'assets
- [x] Réassemblage des chunks découpés et extracteur AuroraX (71 archives → 741 blobs)
- [x] Décodage `.LANG` (16 langues, 13 784 entrées, catalogue animaux/habitats/quêtes/décors)
- [x] Décodage des textures ETC1+alpha → 78 PNG avec manifeste
- [x] **BSPRITE v5** : en-tête + tables de sous-images (modules/atlas, FModules, frames, bornes, AFrames, animations) — 207/207 blobs
- [ ] Définitions de sprites/animations (timelines, transitions, vitesses) et d'interface (positions, tailles)
- [ ] **Bitmap fonts** originales (glyphes + métriques)
- [x] **Carte** : `iav_data.amz` extrait (`tile.data` = grille 11×22 de tuiles 0..4) — reste la correspondance tuile → texture
- [ ] **Audio** : décoder les banques `.mpc` du soundpack (315 sons référencés dans le XML)
- [ ] Clarifier la sentinelle FModule `255/0xC0` (hyperframes), les flags flip/rotation et la méta de queue
- [ ] Cartographier les 741 blobs → ressources du jeu (atlas, UI, cartes, tables, sons)

## Phase 2 — Données de jeu exactes (verrou « mêmes chiffres »)
- [x] Décrypter **« XOR32 »** → XTEA-ECB, clé `0x007FA1E9` (désassemblage de `libiceage.so`)
- [ ] Extraire toutes les tables : 325 animaux, 51 habitats, 294 décorations, 112 bâtiments fun, 1 472 quêtes, niveaux/XP, prix, timers, production, élevage, inventaire
- [x] Décoder le format de **sauvegarde original** `IceAgeMap` (XTEA) — lecture et écriture 1:1 (`research/11-save-format.md`) ; autres fichiers `IceAge*` à faire
- [ ] Décoder la sérialisation binaire des tables de l'archive `21` (animaux, quêtes, décorations…)
- [ ] Recouper chaque table avec le jeu original (captures, sauvegardes, tests en émulateur)
- [ ] Convertisseur : tables originales → données de contenu du moteur Rust (avec provenance)

## Phase 3 — Moteur de jeu 1:1 (`reborn-core`)
- [ ] Isolation 100 % déterministe (temps injecté), aucune dépendance au rendu
- [ ] Carte exacte, caméra, grille, placement, déplacement, collisions
- [ ] Économie exacte : pièces, glands, cœurs, XP, niveaux, déblocages, production hors ligne (production animaux : cycle + récompense depuis `21_001`, confiance moyenne, boucle collecte OK)
- [ ] Boutique exacte, inventaire, décorations, bâtiments fun et collecte
- [ ] Animaux : adoption, familles mâle/femelle/bébé, nurserie, élevage, accélération
- [ ] Quêtes chaînées complètes avec dialogues des personnages (1 472 quêtes)
- [ ] Collections, succès, bonus quotidiens, événements datés
- [ ] Mini-jeux originaux (Kung Fu Scrat, Sid's Egg Rescue)
- [ ] Dino World et missions associées
- [ ] Sauvegardes au format original + reprise hors ligne
- [ ] 16 langues `.LANG` (FR par défaut)

## Phase 4 — Client Linux (`reborn-render`, `reborn-app`)
- [ ] Fenêtre, entrées souris/clavier, résolution de l'original
- [ ] Rendu avec les atlas et polices originaux, mêmes animations et timings
- [ ] UI identique : écrans, positions, transitions, sons
- [ ] Audio original (`.mpc` décodés → sortie directe)
- [ ] Sauvegarde/chargement au format original

## Phase 5 — Validation 1:1
- [ ] Comparaison pixel par pixel avec des captures de l'APK original (émulateur Android)
- [ ] Comparaison de playthrough : mêmes coûts, durées, récompenses, déblocages
- [ ] Lecture d'une sauvegarde originale dans Reborn, et inverse
- [ ] Tests automatisés du moteur sur chiffres exacts

## Phase 6 — Android
- [ ] Portage de `reborn-app` en APK Android (même moteur, même rendu)
- [ ] Entrées tactiles, cycle de vie mobile, stockage local
- [ ] Import des assets depuis l'APK/obb possédé par l'utilisateur (ou cache local)

## Phase 7 — Plus tard
- [ ] Fonctions en ligne (amis, visites de villages, classements, événements serveur) — reportées
- [ ] Extensions de contenu au-delà de l'original
