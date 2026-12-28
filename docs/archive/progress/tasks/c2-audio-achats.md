# C2 — Sons d'achat manquants et couverture audio UI (PC-10)

- **Identifiant** : C2 (worktree `agent/audio-achats`)
- **Objectif** : `sfx_shop_object_buy` et `sfx_shop_object_locked` sont appelés
  par le client mais absents du cache audio local (manifeste : 381 entrées,
  0 `sfx_shop*`). Extraire ces sons depuis l'APK possédé
  (`~/apks/iav_assets` → cache local `~/iav-cache/audio`, **hors dépôt**) en
  s'appuyant sur le `soundpack` XML / `.mpc` et `tools/audio_extract.py`.
  Si un son est réellement absent de l'APK (comme les 212 `.mpc` manquants),
  documenter précisément l'absence et le repli explicite.
  Ajouter un test Python de couverture : chaque libellé `play_label("...")` du
  client figure dans le manifeste audio local ; test ignoré proprement si le
  cache est absent (aucune dépendance au cache utilisateur dans `./dev check`).
- **Priorité** : P1
- **Dépendances** : N3, V11, V12 (fusionnés).
- **Fichiers autorisés** : `tools/audio_extract.py`, `tools/test_infra_audio.py`,
  `research/13-audio.md`, `research/41-audio-banques.md`,
  `docs/progress/audio-achats.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`,
  `Cargo.toml`/`Cargo.lock` racine, `.github/`, `tools/check.sh`,
  `crates/*/AGENTS.md`, `docs/progress/board.md`, code Rust, assets versionnés,
  sauvegardes, secrets.
- **Critères de réussite** : sons présents dans le cache local (ou absence
  documentée), extraction reproductible, test de couverture ajouté, suite Python
  verte.
- **Tests** : `python3 -m unittest discover -s tools -p 'test_infra*.py'` puis
  `./dev agent check`.
- **Livrables** : outil/test + note `docs/progress/audio-achats.md`.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
