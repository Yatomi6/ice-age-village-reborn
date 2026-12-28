# D9 — Actualisation de la page GitHub et des diagrammes

- **Branche** : `agent/readme-actualise`
- **Base** : `c2d4c8e` (« Intègre V11, attribue V12 (plan corrections) et D9 (README) »)
- **Périmètre** : `README.md`, `images/architecture.svg`,
  `images/workflow.svg`, note de tâche.

## Résultat

- `README.md` :
  - « Ce qui fonctionne aujourd'hui » reflète l'état intégré : R9 (scènes,
    liens, boutons, focus), R10b (libellé STUFF, page Événements sans texte
    fabriqué), import APK CLI et Android, APK ARM64 construit et vérifié
    statiquement (test appareil réel en attente), packaging Linux et workflow
    `Release` (tag `v*`, aucun tag publié), référentiel de validation
    (`docs/validation/`, harnais `tools/compare_captures.py` /
    `tools/playthrough_scenarios.py`, passes V5 → V11), workflows CI Linux,
    Android APK, Release et comparaison.
  - Nouvelle section **« 🖼️ État visuel actuel »** : d'une part ce qui est
    constaté (rendu depuis les assets originaux, 0 pixel magenta sur les 45
    captures V11, écrans accessibles au clic réel et au clavier, boutons
    `skin.plate`, focus `F6` visible, transition de panneau, audio actif),
    d'autre part ce qui reste en cours (mise en page d'origine absente, écrans
    R9 de remplacement, menu/pause/options/langue/crédits/contact absents,
    VIP/IAP/événements partiels, statut village absent, mini-jeux verrouillés
    au niveau 1, clic sol vide = achat, pas de confirmation d'achat, boutons
    hors fondu, `Retour` au village, focus persistant, accents limités, sons
    d'achat absents, comparaison pixel 1:1 non établie).
  - Tableau d'architecture complété (`packaging/`, `docs/validation/`,
    `tools/`), démarrage rapide avec `./dev package` / `./dev android` et
    renvoi vers `docs/release.md`.
  - Roadmap et section Documentation actualisées (validation, releases, notes
    de version, guide joueur, FAQ).
  - Flux de contribution passé à 6 étapes pour correspondre au diagramme.
- `images/architecture.svg` : ajout de l'application Android (lanceur, import
  local), des scènes R9, d'une rangée `packaging/ · CI GitHub Actions` et
  `docs/validation · outils de validation`, cache local conservé en pied.
- `images/workflow.svg` : cycle en 6 étapes (Board, Worktree, Travail, Check,
  Finish, Intégration), encarts Validation (`docs/validation/`, rapports
  V5 → V11, `tools/compare_captures.py`) et Release (tag `v*` → AppImage,
  archive, APK ARM64, `SHA256SUMS`).

## Vérifications

- Rendu des deux SVG avec `rsvg-convert` (1920 px) puis contrôle visuel des
  images : aucun texte tronqué, débordant ou chevauché.
- `python3 tools/infra/links.py` : tous les liens Markdown locaux valides
  (exécuté aussi dans `./dev agent check`).
- Chemins d'images vérifiés (`images/readme-banner-3c4e67.jpg`,
  `images/architecture.svg`, `images/workflow.svg`).
- `./dev agent check` : **réussi** (code 0) — garde Git, liens, format des
  modules, build, tests workspace (dont 52 tests Python), Clippy (avertissements
  `collapsible_if` préexistants dans `reborn-app`, hors périmètre).
- `git diff --check` : aucun problème d'espaces.

## Limites

- Les faits proviennent des notes existantes (`docs/validation/rapport-v11.md`,
  `docs/release.md`, `docs/android.md`, `CHANGELOG.md`, `PROGRESS.md`) ; aucune
  nouvelle capture ni vérification à l'écran n'a été refaite dans cette tâche
  documentaire.
- `PROGRESS.md`, `ROADMAP.md` et `docs/developpement.md` ne sont pas dans le
  périmètre autorisé : certaines de leurs mentions restent antérieures
  (ex. « client graphique Android reste à porter » dans `docs/developpement.md`).
- Les SVG ne listent pas les écarts 1:1 (renvoyés au README et au rapport V11).
- La refonte UI 1:1 (R11) et le plan de correction (V12) ne sont pas encore
  intégrés ; le README les présente comme engagés, sans chiffres inventés.

## Prochaine vérification

- Réintégrer le README quand R11/V12 seront fusionnés (état visuel, écrans,
  comparaison pixel) et aligner alors `PROGRESS.md` / `ROADMAP.md`.
