# C8 — Références originales appariées pour PC-01 (R10)

- **Identifiant** : C8 (worktree `agent/references-originales`)
- **Objectif** : produire des références originales **appariées** (résolution
  identique 1280×720 et 938×522, état de sauvegarde égal) de l'APK possédé, hors
  dépôt dans `~/iav-validation/references/`, et consigner le protocole et les
  limites dans   `research/58-references-originales.md`.
  Sans code, sans modification du client.
- **Priorité** : P2 (non bloquante, PC-01 remplacé par UI Reborn)
- **Dépendances** : aucune (non bloquante, PC-01 remplacé par UI Reborn).
- **Accès jeu original (vérifié le 27 déc. 2026, R16)** : utiliser **adb**
  (`adb devices` : `192.168.240.112:5555`) et le harnais `tools/orig_capture.py`.
  Voir `research/59-captures-animations.md`. Le jeu s'arrête sur l'invite
  tutorielle et les taps adb simples ne l'avancent pas : diagnostiquer et
  débloquer cette interaction avant les captures (coordonnées réelles vs
  fenêtre, `adb shell wm size`, `input tap/swipe/motionevent`, focus). Sans
  root ni modification de l'APK. Profil « Yatomi » niveau 36. Sorties
  uniquement dans `~/iav-validation/references/` (hors dépôt) ; aucun contenu
  propriétaire dans le dépôt.
- **Fichiers autorisés** : `research/58-references-originales.md`,
  `docs/progress/references-originales.md`, sorties locales hors dépôt
  `~/iav-validation/references/`.
- **Fichiers interdits** : tout fichier du dépôt autre que les deux notes,
  `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock` racine, `.github/`,
  `tools/check.sh`, `crates/*/AGENTS.md`, `docs/progress/board.md`, code,
  assets versionnés, sauvegardes, secrets.
- **Critères de réussite** : procédure reproductible documentée et, si l'accès
  est disponible, au moins une paire de captures originales appariées par écran.
- **Tests** : `./dev agent check` (documentaire).
- **Livrables** : notes + captures locales hors dépôt.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
