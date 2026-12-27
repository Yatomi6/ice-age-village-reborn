# Feuille de route — Ice Age Village: Reborn (Rust)

Objectif : **rejouer le vrai jeu** — mêmes comportements, mêmes chiffres, mêmes
sauvegardes, mêmes assets et sons — en Rust. Cibles : application **Linux**, puis
**APK Android**.

Le code et les données de jeu sont écrits par nous. Les **assets originaux**
(textures, sons, polices, textes, tables) sont chargés à l'exécution depuis un
cache local alimenté par l'APK possédé par l'utilisateur. Le dépôt GitHub est
**public** depuis le 26 décembre 2026 : **aucun contenu propriétaire** (APK,
assets extraits, tables, textes `.LANG`, sons, sauvegardes, secrets) n'est
versionné ; tout reste hors Git (`.gitignore`, `tools/infra/guard.py`).

## Stratégie au 27 décembre 2026 — 1:1 par fonctions décodées, UI d'abord

La direction « UI Reborn » du 26 décembre est **remplacée**. L'interface
reste notre propre code Rust, mais elle ne sert plus de source de vérité :
chaque écran et chaque comportement visé par le 1:1 doit venir d'une fonction
ou d'une donnée décodée du jeu original.

- **Priorité : HUD et interface.** On commence par les panneaux UI, car c'est
  la priorité du propriétaire et la partie la plus difficile (bloc de code
  fusionné, callbacks indirects). Si la méthode fonctionne pour l'UI, elle
  sera réutilisée pour le reste du jeu.
- **Chaîne de décodage** : un opérateur Ghidra prépare des dossiers par
  fonction ou par panneau, hors dépôt (`~/iav-reverse/`). Les agents Rust
  lisent ces dossiers et réimplémentent la logique dans notre code. Aucun
  pseudocode brut ni contenu propriétaire n'entre dans Git.
- **Cibler d'abord les fonctions UI** : gestionnaire de panneaux, branches de
  dessin, textes et clips, boutons et callbacks, zones cliquables, transitions.
  On ignore pour l'instant le moteur de rendu, l'audio, le réseau, la
  plateforme et les bibliothèques standard. Les 58 000 fonctions ne sont pas
  toutes utiles : on part des actions du joueur et du graphe d'appels.
- **Valeurs data-driven** : les tables `21_0xx` restent la source des valeurs
  (prix, quêtes, niveaux, animaux). Ghidra donne la logique et les constantes
  d'interface. Chaque valeur reprise garde sa provenance et sa confiance.
- **Organisation à deux agents** : FreePi est l'opérateur Ghidra UI (tâches
  bornées, sans Rust). FreeBuff implémente l'UI et intègre. Les fichiers
  communs (`main.rs`, `Cargo.*`, `PROGRESS.md`, board, CI) restent à
  l'intégrateur. Si FreePi est trop lent sur Ghidra, les rôles s'inversent
  pour un lot.
- **Validation** : le propriétaire teste lui-même le 1:1 en essayant le jeu.
  Les tests automatiques et les captures locales hors dépôt restent utilisés
  pour éviter les régressions et comparer avant/après.

Suivi détaillé : [docs/progress/board.md](docs/progress/board.md),
[PROGRESS.md](PROGRESS.md). Ancienne direction UI Reborn conservée comme
historique dans [docs/design/ui-reborn.md](docs/design/ui-reborn.md) et les
lots C5..C17.

### Feuille de route UI 1:1

1. **C21 (FreePi, Ghidra exclusif)** : cartographier les 116 panneaux UI —
   identifiant, branche d'entrée, écran probable, clés `.LANG`, callbacks,
   inconnues. Livrable `research/64-ui-panneaux.md`.
2. **C22 (FreeBuff)** : socle UI et références locales — inventaire des écrans
   et modules, module HUD dédié, conventions de modules par panneau, captures
   locales de référence. Aucun changement visuel.
3. **Panneaux un par un** : dossier Ghidra complet du panneau choisi, puis
   implémentation Rust, tests et essai visuel par le propriétaire. Ordre
   indicatif : fin du HUD, menu pause/options, boutique, élevage/nurserie,
   collections et quêtes, VIP/IAP/événements, social et carte du monde,
   mini-jeux et tutoriel. L'ordre exact sera fixé par C21.
4. **Ensuite seulement** : étendre la même méthode aux logiques de jeu
   (économie, quêtes, élevage, sauvegarde) et à Android.

## Phase 0 — Socle Rust ✅
- [x] Workspace `reborn-formats`, `reborn-import`, `reborn-core`, `reborn-render`, `reborn-app` ; build, tests et Clippy verts en CI Linux.
- [x] Dépôt public : garde-fous `.gitignore` + `tools/infra/guard.py`, aucun contenu propriétaire versionné.
- [x] Outillage : `./dev` (check, package, Android, agent), CI Linux / Android / Release / comparaison.
- [x] Ancien prototype TypeScript supprimé.

## Phase 1 — Formats ✅
- [x] Extraction complète et vérifiée : 741 blobs AuroraX, 149 textures, 31 tables `21_0xx`, 16 langues, 381 WAV, 146 entrées `.amz`.
- [x] Formats décodés : AuroraX, BSPRITE/ETC1, `.LANG`, XTEA (« XOR32 »), AMZ, cartes de village, audio `.mpc`, tables `21_0xx`, sauvegardes `IceAge*`.
- [x] Polices et mapping glyphe → Unicode (F1, F2, C3 : accents français et apostrophe).
- [x] Import automatique APK → cache local (`reborn-import`, I2/I3) et importeur Android.

## Phase 2 — Données de jeu ✅ (large couverture)
- [x] 31/31 tables `21_0xx` couvertes par des parseurs ; 27 ré-encodées à l'identique (round-trip octet pour octet, E5/E6).
- [x] Sauvegardes originales `IceAge*` lues et écrites (XTEA), robustesse et compatibilité (S1, S3).
- [x] Valeurs documentées avec provenance et confiance dans `research/` et `docs/design/`.
- [ ] Confirmer en jeu les valeurs encore en confiance moyenne (ex. `reward_b`, barèmes mini-jeux/Dino : C4).

## Phase 3 — Moteur déterministe (`reborn-core`) ✅
- [x] Village, grille, collisions et placement ; économie, boutique, inventaire, production (E1, V1, B2, E3).
- [x] Quêtes, récompenses, dialogues ; niveaux, XP, déblocages (Q1, T2, L2, G2).
- [x] Élevage, familles, nurserie ; collections, succès, événements ; mini-jeux et Dino World (G1, A1, A2, K1, T1, M1, W1).
- [x] Audio déterministe à temps injecté (N1, N2) ; façade de jeu et sauvegarde unifiée (G2).
- [ ] Finaliser les barèmes de récompenses mini-jeux/Dino/loterie (C4, Ghidra).

## Phase 4 — Client Linux (`reborn-render`, `reborn-app`) 🟡
- [x] Écran titre, village isométrique avec textures originales, panneaux (boutique, quêtes, nurserie, collections, succès, mini-jeux, déblocages), scènes R9 et audio (R7, R8, R9, R10b, R11, N4, L3).
- [x] Sauvegarde/reprise au format original ; packaging Linux (AppImage, archive, PKGBUILD) et workflow Release.
- [ ] **UI 1:1 décodée (priorité)** : le HUD C20 est partiellement aligné sur C19 ; C21 cartographie les panneaux ; C22 prépare le socle ; puis chaque panneau est décodé avec Ghidra et réimplémenté.
- [ ] Les écrans UI Reborn existants (C5..C17) restent une base de travail temporaire, à remplacer panneau par panneau par les versions décodées.
- [ ] Correctifs client et références originales : à reprendre dans le flux UI 1:1.

## Phase 5 — Validation 🟡
- [x] Référentiel de 11 écrans, harnais de comparaison (H1), scénarios (H2/V6), campagnes V5 → V11 et CI comparaison.
- [x] Comparaison des chiffres et scénarios de jeu (coûts, durées, récompenses, déblocages).
- [ ] Validation manuelle 1:1 par le propriétaire : il essaie le jeu et signale les écarts.
- [ ] Comparaison avec l'original : valeurs, sauvegardes, captures et écrans, avec l'aide du harnais local hors dépôt.
- [ ] L'ancienne validation « UI Reborn » (V13) est remplacée par la validation 1:1 des panneaux décodés.

## Phase 6 — Android 🟡
- [x] APK ARM64 `org.reborn.app` (API 26+, cible 33) construit et vérifié statiquement (alignement, signature, DEX, JNI) ; import local d'un APK possédé dans le stockage privé ; CI Android.
- [x] Test réel sur appareil ou émulateur effectué (P7) ; limites matérielles documentées (`docs/android.md`).
- [ ] Reporter les panneaux UI 1:1 validés dans l'APK après validation Linux.

## Phase 7 — En ligne ⏸️ (reporté)
- [ ] Fonctions en ligne (amis, visites de villages, classements, événements serveur) — `server/` vide, plus tard.
- [ ] Extensions de contenu au-delà de l'original.
