# C8 — Références originales (transmission)

- **Branche** : `agent/references-originales`
- **Base** : `70a6ce1489259593fa3f4b8e38a100d66f251d6a`
- **Périmètre** : `research/58-references-originales.md`,
  `docs/progress/references-originales.md`, captures sous
  `~/iav-validation/references/`.
- **Résultat** : une paire PNG locale du village pendant le tutoriel, en
  1280×720 et 938×522, après la première étape d’achat/placement du paresseux.
  Aucune action de jeu n’a été envoyée entre les deux captures. `wm size reset`
  a restauré la taille Android initiale.
- **Diagnostic** : le device ADB est disponible et l’activité du jeu restait
  focalisée côté Android sans mettre la fenêtre Waydroid au premier plan sur le
  bureau. Les taps ADB n’étaient pas reproductibles ; `motionevent DOWN/UP` a
  validé le placement et fait avancer le tutoriel. La méthode, les coordonnées,
  la séquence d’achat et les limites sont consignées dans la note de recherche.
- **Écart bloquant** : le profil visible est niveau 1, pas Yatomi niveau 36.
  La paire est une référence partielle de tutoriel, sans empreinte de
  sauvegarde ; toutes les autres scènes restent à capturer. La fenêtre hôte
  n’a pas été focalisée après la consigne utilisateur.
- **Fichiers locaux** :
  `~/iav-validation/references/original-village-tutoriel-1280x720.png`,
  `~/iav-validation/references/original-village-tutoriel-938x522.png` et
  `~/iav-validation/references/profile-level1-diagnostic.png` (preuve
  diagnostique, non-référence).
- **Commandes exécutées** : `adb devices -l`, `adb shell wm size`,
  `adb shell wm density`, `adb shell input tap/swipe/motionevent`,
  `adb shell screencap`, `adb pull`, `python3 tools/orig_capture.py info`
  (lecture seule), `python3 tools/orig_capture.py click` (uniquement avant la
  consigne de ne pas focaliser Waydroid), `git status -sb`,
  `./dev agent conflicts --mine`, vérification `file` et `sha256sum` des PNG.
- **Tests/checks** : `./dev agent check` réussi (code de sortie 0 ; suites Rust
  et 88 tests Python OK, build/Clippy achevés avec des avertissements
  non bloquants). `git diff --cached --check` et
  `python3 tools/infra/guard.py` réussis. Aucun code modifié.
- **Prochaine vérification** : reprendre avec le profil demandé et poursuivre
  les paires via ADB uniquement, sans ramener Waydroid au premier plan.
