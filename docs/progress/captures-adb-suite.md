# R19 — Captures originales appariées par ADB

- **Branche / base** : `agent/captures-adb-suite`, base vérifiée
  `83d810d9ff9be5ded08dfd371497d881d88980b2`.
- **Périmètre** : `research/60-captures-adb-suite.md`,
  `docs/progress/captures-adb-suite.md`, références locales uniquement sous
  `~/iav-validation/references/`.
- **État main** : `git log main -5 --oneline` montre C13 intégrée et C14
  attribuée. `git status -sb` était propre avant les modifications ; `./dev
  agent conflicts --mine` a retourné `0 shared path(s)`.
- **Fiche de tâche** : `docs/progress/tasks/r19-captures-adb-suite.md`
  n'existe pas dans ce worktree. Le prompt R19 lu depuis `main` décrit l'état
  ADB antérieur et son chemin de note de référence.
- **Résultat ADB** : `timeout 8 adb devices` répond
  `192.168.240.112:5555 device`, mais `timeout 8 adb shell echo ok` expire
  (code 124). Arrêt immédiat des essais ADB, sans reconnexion ni autre appel.
  Aucun geste de jeu, nouvelle capture, changement de résolution ou reset
  n'a été tenté par R19.
- **État externe communiqué** : Waydroid/conteneur RUNNING, taille 476×259,
  lanceur Android au premier plan. Non revérifiable par R19 faute de réponse
  shell ; fenêtre non focalisée et aucune entrée hôte/uinput utilisée.
- **Référence conservée** : la paire C8 locale a été vérifiée (PNG
  1280×720 et 938×522, hashes consignés dans `research/60`). Elle reste une
  référence antérieure, unique scène appariée ; aucune capture R19.
- **Profil et couverture** : C8 avait observé le niveau 1, pas Yatomi niveau
  36 ; profil courant non vérifié. Aucun nouvel écran atteint. Les niveaux
  Kung Fu Scrat 3, Sid's Egg Rescue 30 et Dino World 25/35 viennent de
  `21_018` (`research/28-mini-jeux-dino.md`), confiance élevée pour les
  seuils extraits, sans observation du profil R19.
- **Vérifications exécutées** : `timeout 8 adb devices`,
  `timeout 8 adb shell echo ok`, `git status -sb`,
  `./dev agent conflicts --mine`, `git log main -5 --oneline`,
  `git rev-parse HEAD`, `file` et `sha256sum` sur les deux PNG C8.
- **Limite / reprise** : attendre une réponse fonctionnelle du shell avant
  toute autre commande ADB. Vérifier la taille 476×259 puis restaurer la
  résolution selon le protocole avant les gestes `motionevent DOWN/UP` et
  les captures appariées. Les deux notes documentent les résultats réels de
  cette reprise et préservent explicitement la paire C8 antérieure.
