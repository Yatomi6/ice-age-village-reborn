# N3 — Correspondance sfx/banques audio et contrôle de couverture

- **Identifiant** : N3 (worktree `agent/audio-banques`)
- **Objectif** : vérifier et outiller la correspondance entre les identifiants
  `sfx_*`/musiques référencés par les tables et les banques `.mpc`/WAV
  extraites : liste des sons manquants, doublons, non référencés, et script de
  contrôle reproductible avec tests.
- **Priorité** : P1
- **Dépendances** : N1 (documentée), `~/iav-cache` et WAV extraits en lecture
  seule.
- **Fichiers autorisés** : `tools/audio_coverage.py` (nouveau),
  `tools/test_infra_audio.py` (nouveau), `research/41-audio-banques.md`,
  `docs/progress/audio-banques.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock`
  racine, `.github/`, `tools/check.sh`, `crates/*/AGENTS.md`,
  `crates/reborn-app/src/main.rs`, assets/sauvegardes/secrets.
- **Critères de réussite** : script stdlib reproductible, rapport par famille de
  sons, tests sur données synthétiques, aucun fichier audio dans Git.
- **Tests** : `python3 -m unittest discover -s tools -p 'test_infra*.py'` ;
  `./dev agent check`.
- **Livrables** : outil + tests + doc + note de tâche.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
