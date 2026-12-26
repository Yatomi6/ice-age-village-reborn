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

## Stratégie au 26 décembre 2026

- **Direction UI Reborn** : l'interface (HUD, menus, panneaux) est **reconstruite
  par nous** à partir des 28 captures du jeu original (`screenshots/`, hors Git).
  La conformité pixel 1:1 de l'interface n'est plus bloquante. Lot R12 (design
  system) puis C9 (kit `ui_reborn.rs` + HUD), C10..C13 et C5..C7.
  Voir [docs/design/ui-reborn.md](docs/design/ui-reborn.md).
- **Valeurs de gameplay data-driven** : les règles restent sourcées (tables
  `21_0xx`, `libiceage.so`, captures) et proviennent du cache local, jamais
  codées en dur. Chaque valeur garde sa provenance et son niveau de confiance.
- **Validation** : le harnais de comparaison reste utile pour les chiffres, les
  scénarios et le rendu ; la validation de l'UI Reborn est prévue en V13.

Suivi détaillé : [docs/progress/board.md](docs/progress/board.md),
[PROGRESS.md](PROGRESS.md), plan actif
[docs/validation/plan-corrections-1to1.md](docs/validation/plan-corrections-1to1.md).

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
- [ ] **UI Reborn** : socle `ui_reborn.rs` + HUD (C9), puis boutique/inventaire (C10), nurserie (C11), carte/social (C12), mini-jeux (C13), menu pause/options (C5), VIP/événements (C6), statut/social (C7).
- [ ] Correctifs client en cours (C1) et références originales non bloquantes (C8).

## Phase 5 — Validation 🟡
- [x] Référentiel de 11 écrans, harnais de comparaison (H1), scénarios (H2/V6), campagnes V5 → V11 et CI comparaison.
- [x] Comparaison des chiffres et scénarios de jeu (coûts, durées, récompenses, déblocages).
- [ ] Validation de l'UI Reborn (V13) : parcours QoL et absence de régressions, hors dépôt.
- [ ] Comparaison pixel 1:1 de l'interface : **non bloquante** (remplacée par UI Reborn).

## Phase 6 — Android 🟡
- [x] APK ARM64 `org.reborn.app` (API 26+, cible 33) construit et vérifié statiquement (alignement, signature, DEX, JNI) ; import local d'un APK possédé dans le stockage privé ; CI Android.
- [x] Test réel sur appareil ou émulateur effectué (P7) ; limites matérielles documentées (`docs/android.md`).
- [ ] Reporter les lots UI Reborn (C9..C13, C5..C7) dans l'APK après validation Linux.

## Phase 7 — En ligne ⏸️ (reporté)
- [ ] Fonctions en ligne (amis, visites de villages, classements, événements serveur) — `server/` vide, plus tard.
- [ ] Extensions de contenu au-delà de l'original.
