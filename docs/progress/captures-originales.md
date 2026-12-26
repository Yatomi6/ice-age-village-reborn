# R15 — Harnais de captures du jeu original

- **Branche/base** : `agent/captures-original`, base vérifiée dans le worktree.
- **Périmètre** : `tools/orig_capture.py`,
  `tools/test_infra_orig_capture.py`,
  `research/57-captures-originales.md`; aucun fichier interdit ni contenu
  propriétaire ajouté.
- **Résultat** : CLI `info`, `shot`, `record` (MP4/GIF, PNG conservés),
  `move`, `click`, `key` et `--dry-run`. Contrôle de la fenêtre Waydroid,
  du bureau/focus et du curseur, retour au bureau et position de curseur
  initiaux, refus de sortie dans le dépôt.
- **Validation** : 11 tests synthétiques verts avec
  `bash tools/agent.sh env python3 -m unittest tools/test_infra_orig_capture.py`.
  Essai Waydroid réel `info` + `shot` réussi (PNG 1168×730 dans `/tmp`),
  ainsi que `move`, un clic gardé et un enregistrement MP4 de 1 s à 2 fps
  (2 PNG conservés en frames dans `/tmp`). Le bureau 2 est revenu après
  chaque action. `bash tools/agent.sh env ./dev agent check` réussi ; seul
  avertissement affiché : champ `workspace.package.authors` inutilisé.
- **Limites** : résolution uinput absolue actuellement définie à
  1920×1080 ; aucune donnée privée de l'application lue directement. La
  fenêtre Waydroid n'était plus présente à la vérification finale, après les
  essais réels ; une nouvelle action CLI exige qu'elle soit visible.
