# Feuille de route — Ice Age Village: Reborn (Rust)

Objectif : rejouer le vrai jeu — mêmes comportements, mêmes chiffres, mêmes
sauvegardes, mêmes assets et sons — en Rust. Cibles : application **Linux**,
puis **APK Android**. Dépôt public depuis le 26 décembre 2026 : aucun contenu
propriétaire versionné.

## Stratégie courante — 28 décembre 2026

L'interface « inventée » (base UI Reborn et panneaux non prouvés) a été
retirée. La reconstruction repart des **fonctions décodées** et des **données
de l'APK**, sans rien inventer.

Règles :

- **Rien n'est codé sans source** : fonction décodée (adresse Ghidra), table
  `21_0xx`, clé `.LANG`, asset de l'APK.
- **Une absence de preuve est signalée** dans [`UNKNOWNS.md`](UNKNOWNS.md) ;
  aucune valeur par défaut, aucun repli, aucun texte inventé.
- **Tranches verticales** : on suit le parcours joueur, une seule tranche
  active à la fois.
- **Preuve visuelle** : comparaison capture/capture avec l'original et essai
  du propriétaire avant de déclarer une tranche terminée.

Suivi : [docs/progress/board.md](docs/progress/board.md) ·
Décision : [docs/decisions/2026-12-28-purge-et-reconstruction.md](docs/decisions/2026-12-28-purge-et-reconstruction.md).

### Ordre des chantiers

1. **Démarrage** (tranche 1) : lancement, écran(s) de chargement, écran titre,
   entrée dans le village. Décoder les fonctions et ressources réelles.
2. **Village à l'image** (tranche 2) : terrain accessible/inaccessible, caméra
   initiale, HUD (barre XP, statue du village, VIP, badge quêtes).
3. **Interactions du monde** (tranche 3) : glisser/zoom, clic sur un animal,
   une attraction ou une décoration → fiche réelle ; petits animaux ; collecte.
4. **Quêtes** (tranche 4) : compteur exact et dépliage de l'onglet.
5. **Panneaux** dans l'ordre du joueur : boutique, inventaire et collections,
   nurserie, succès/déblocages, VIP/événements, paramètres.
6. **Boucle de jeu** : économie, production, timers et sauvegarde, uniquement
   adossées aux écrans et tables déjà sourcés.
7. **Android** : reporter les écrans validés dans l'APK après validation Linux.

## Acquis conservés

### Phase 0 — Socle Rust ✅
- Workspace : `reborn-formats`, `reborn-import`, `reborn-core`, `reborn-render`, `reborn-app`.
- Dépôt public avec garde-fous `.gitignore` + `tools/infra/guard.py`.
- Outillage `./dev` (check, package, Android, agent) et CI Linux/Android/Release.

### Phase 1 — Formats ✅
- Extraction vérifiée : 741 blobs AuroraX, 149 textures, 31 tables `21_0xx`,
  16 langues, 381 WAV, 146 entrées `.amz`.
- Formats décodés : AuroraX, BSPRITE/ETC1, `.LANG`, XTEA, AMZ, cartes de
  village, audio `.mpc`, tables `21_0xx`, sauvegardes `IceAge*`.
- Polices et mapping glyphe → Unicode, import automatique APK → cache local.

### Phase 2 — Données de jeu ✅ (large couverture)
- 31/31 tables couvertes par des parseurs ; 27 ré-encodées à l'identique.
- Sauvegardes originales `IceAge*` lues et écrites (XTEA), robustesse testée.
- Valeurs documentées avec provenance et confiance dans `research/`.
- Points en confiance moyenne à confirmer en jeu (voir `UNKNOWNS.md` U020).

### Phase 3 — Moteur déterministe (`reborn-core`) ✅ (conservé)
- Village, économie, boutique, inventaire, production ; quêtes, récompenses,
  dialogues ; niveaux, XP, déblocages ; élevage et familles ; collections,
  succès, événements ; mini-jeux ; audio déterministe.
- À réutiliser derrière les écrans décodés ; ne pas s'en servir pour justifier
  une interface non sourcée.

### Phase 4 — Client (`reborn-render`, `reborn-app`) 🚧 en reconstruction
- Étape 0 : interface inventée supprimée, coquille de diagnostic, registre des
  inconnues.
- Primitives de rendu conservées (composition, glyphes, export SVG).
- Prochaine étape : tranche 1 (démarrage).

### Phase 5 — Validation 🔧 à refaire
- Les anciennes campagnes (fiches V/R/C) sont archivées et ne valent plus
  preuve pour la nouvelle interface.
- Recette visuelle à recréer par tranche, avec références privées hors dépôt.

### Phase 6 — Android 🟡
- APK ARM64 `org.reborn.app` construit et vérifié statiquement, import local
  d'un APK possédé ; test matériel effectué (limites dans `docs/android.md`).
- Le client Android sera mis à jour après validation Linux des tranches.

### Phase 7 — En ligne ⏸️ (reporté)
- Amis, visites de villages, classements, événements serveur : `server/` vide.
