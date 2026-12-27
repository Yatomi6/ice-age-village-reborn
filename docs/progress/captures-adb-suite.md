# R19 — Captures originales appariées par ADB

- **Branche** : `agent/captures-adb-suite`
- **Base de ce worktree** : `28fa15c783150722e0feb832838a65b29b2aa706`.
  `main` a avancé pendant la session ; son HEAD observé ensuite est
  `5d3734a04e021c3b9afab1ddb7e831e6978721fe`.
- **Dépendances** : C8 et R16 intégrées à `main` (commits de notes
  `research/58` : `f8d1536`, `research/59` : `2666af2`). La fiche
  `docs/progress/tasks/r19-captures-adb-suite.md` n'existe pas dans ce worktree.
- **Périmètre** : `research/60-captures-adb-suite.md`,
  `docs/progress/captures-adb-suite.md`, références locales uniquement sous
  `~/iav-validation/references/`.
- **Résultat** : aucune nouvelle capture ni entrée de jeu. Les appels
  `adb shell wm size` et `adb shell id` expirent (124), bien que
  `adb devices -l` rapporte l'appareil `device`. Aucun changement de
  résolution, geste, root, uinput, modification APK ou focus hôte. La paire
  C8 existante, ses dimensions et ses empreintes sont consignées dans
  `research/60-captures-adb-suite.md`.
- **Profil** : le dernier profil observé par C8 est niveau 1, pas Yatomi niveau
  36. Profil courant non revérifiable pendant R19 à cause du shell ADB bloqué.
- **Conflits** : `./dev agent conflicts --mine` a été exécutée, mais a échoué
  avec `FileNotFoundError` sur `/tmp/tmp.N2Xj54GZ2p/test` pendant l'inspection
  d'un worktree. Le rapport affichait `0 shared path(s)` avant l'exception ;
  le contrôle complet reste donc non confirmé.
- **État des scènes** : seule la paire C8 du tutoriel est disponible aux deux
  dimensions. GOALS, dialogue de quête, confirmation, états de nurserie et
  résultat ne sont pas vérifiés en paire R19. Les niveaux de déblocage des
  mini-jeux proviennent de `21_018` (`research/28-mini-jeux-dino.md`), non
  d'une observation en jeu pendant cette session.
- **Commandes exécutées** : `git status -sb`, `git log main -5 --oneline`,
  recherche des commits touchant `research/58` et `research/59`,
  `./dev agent conflicts --mine`, `./dev agent status`,
  `git worktree list --porcelain`, `adb devices -l`,
  `adb shell wm size`, `adb shell id`, `adb reconnect device`,
  `file`, `sha256sum`. Les requêtes ADB shell et la reconnexion ont expiré ou
  été interrompues ; aucun geste de jeu n'a été envoyé.
- **Vérifications** : `file` confirme les PNG existants en 1280×720 et
  938×522 ; empreintes SHA-256 consignées. `bash tools/agent.sh env ./dev
  agent check` a réussi (exit 0 : build, tests Rust, Clippy et 117 tests
  Python). Avertissements Clippy non bloquants. `python3
  tools/infra/guard.py` et `git diff --cached --check` ont réussi.
- **Limites / reprise** : rétablir ADB shell sans focaliser Waydroid, relire
  profil et activité, avancer avec `motionevent DOWN/UP`, puis capturer
  seulement les états réellement atteints et réinitialiser la résolution.
