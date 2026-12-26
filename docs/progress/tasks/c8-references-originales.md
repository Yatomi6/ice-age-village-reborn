# C8 — Références originales appariées pour PC-01 (R10)

- **Identifiant** : C8 (worktree `agent/references-originales`)
- **Objectif** : produire des références originales **appariées** (résolution
  identique 1280×720 et 938×522, état de sauvegarde égal) de l'APK possédé, hors
  dépôt dans `~/iav-validation/references/`, et consigner le protocole et les
  limites dans `research/55-references-originales.md`.
  Sans code, sans modification du client.
- **Priorité** : P0 (débloque PC-01)
- **Dépendances** : APK original possédé (`~/apks/iav_orig-resign-aligned.apk`
  ou `iav-offline.apk`) et accès appareil/émulateur.
- **Blocage connu (26 déc. 2026)** : `waydroid status` = RUNNING, mais
  `adb connect 192.168.240.2:5555` renvoie « No route to host / device
  offline » et `waydroid shell` exige root. Si l'accès n'est pas possible,
  isoler la procédure dans la note et signaler le blocage à l'orchestrateur.
- **Fichiers autorisés** : `research/55-references-originales.md`,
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
