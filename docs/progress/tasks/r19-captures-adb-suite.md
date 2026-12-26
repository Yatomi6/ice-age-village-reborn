# R19 — Captures originales appariées par adb (suite C8/R16)

- **Identifiant** : R19 (worktree `agent/captures-adb-suite`)
- **Objectif** : reprendre la méthode adb validée par C8
  (`research/58-references-originales.md` : `input motionevent DOWN/UP`
  débloque les boutons du tutoriel là où `input tap` échoue) et produire des
  références appariées supplémentaires pour les écrans utiles à C14/C15/C16 :
  - avancer dans le tutoriel de première partie par adb et capturer les
    étapes (invite, placement, objectifs, transitions, textes) ;
  - capturer si atteignable : panneau des objectifs (`GOALS`), popup de quête,
    dialogue à étapes, confirmation, nurserie (nid vide / en cours / prêt),
    menu des mini-jeux, écran de résultat ;
  - chaque écran capturé en paire 1280×720 et 938×522 (`wm size`, sans entrée
    de jeu entre les deux, puis `wm size reset`), sorties **hors dépôt** dans
    `~/iav-validation/references/` ;
  - documenter dans `research/60-captures-adb-suite.md` : méthode adb,
    séquences observées, déclencheurs, limites, niveaux requis (provenance
    tables/`research/28-mini-jeux-dino.md`, confiance), et ce qui reste
    inaccessible.
- **Priorité** : P2
- **Dépendances** : C8 (`research/58`), R16 (`research/59`), R15
  (`tools/orig_capture.py`), R14 (spécification des écrans secondaires).
- **Accès jeu** : **adb uniquement** (`adb devices` : `192.168.240.112:5555`),
  sans root ni modification de l'APK. Ne pas mettre la fenêtre Waydroid au
  premier plan (consigne utilisateur) ; aucune entrée hôte/uinput. Session
  moddée (XP × 100, dépenser = gagner), usage libre ; noter le profil réel
  observé (C8 a vu un profil niveau 1, différent du profil Yatomi niveau 36).
- **Fichiers autorisés** : `research/60-captures-adb-suite.md`,
  `docs/progress/captures-adb-suite.md`, sorties locales hors dépôt
  `~/iav-validation/references/`. Aucun code, aucun autre fichier du dépôt.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `docs/progress/board.md`, assets, sauvegardes, secrets.
- **Critères de réussite** : protocole reproductible documenté ; au moins une
  nouvelle paire par écran atteint ; limites précises pour le reste.
- **Tests** : `./dev agent check` (documentaire).
- **Livrables** : note `research/60` + captures locales hors dépôt.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
