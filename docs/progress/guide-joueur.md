# D5 — Guide du joueur et FAQ

- **Branche** : `agent/guide-joueur`
- **Périmètre** : documentation utilisateur uniquement, sans modification de
  code ni d'assets.
- **Fichiers touchés** : `docs/joueur.md`, `docs/faq.md`,
  `docs/progress/guide-joueur.md`.

## Résultat

- `docs/joueur.md` : prérequis Linux, installation et compilation, import de
  l'APK possédé (import automatique `reborn-import` et compléments sons/glyphes
  /liste de mots non couverts par l'importeur), lancement et variables
  d'environnement, commandes clavier/souris par contexte, sauvegardes,
  dépannage et limites connues.
- `docs/faq.md` : questions fréquentes sur les assets, l'import, le lancement,
  les sauvegardes, le dépannage et la contribution, avec renvois vers les
  documents existants.
- Sources utilisées : `docs/linux.md`, `docs/import.md`,
  `docs/developpement.md`, `docs/infrastructure.md`, `README.md`,
  `docs/progress/tasks/d5-guide-joueur.md`, `research/15-local-progress.md`,
  `research/16-extraction-complete.md`, `docs/mod-example.json`.

## Vérifications factuelles

Les touches, valeurs par défaut et comportements ont été relus dans le code du
client pour éviter toute promesse non vérifiée : écran d'accueil, curseur de
placement, panneaux (boutique, quêtes, nurserie, collections, succès,
déblocages), mini-jeux, audio (`F8`, `=`, `-`, `REBORN_NO_AUDIO`,
`REBORN_AUDIO_VOLUME`, `REBORN_AUDIO_MUTE`), sauvegarde (`REBORN_SAVE`,
compagnon `IceAgeMap.reborn.json`, `IceAgePlayerVO`, transaction
`.reborn-pending`/`.reborn-backup`), chargement audio
(`<cache>/audio/manifest.tsv`), police `fonts/glyph-map.json` et langue
(`22.pak_001.bin` puis `22.pak_000.bin`).

## Limites

- Aucun test d'exécution du client n'a été fait dans ce lot documentaire : la
  documentation décrit le comportement du code et des guides existants, pas une
  validation en jeu.
- Les nombres de textures/échecs d'un APK précis ne sont pas repris comme
  garantie dans le guide ; seul le principe des entrées `failed` est expliqué,
  avec renvoi vers `docs/import.md` et le bilan d'extraction.

## Tests exécutés

- `python3 tools/infra/links.py` puis contrôle des liens relatifs des deux
  nouveaux fichiers (git ls-files ne couvre pas les fichiers non suivis) :
  aucun lien manquant.
- `./dev agent check` : code de sortie 0. Build, tests Rust (un ignoré), Clippy
  et 52 tests Python d'infrastructure réussis ; seuls les avertissements
  préexistants hors périmètre subsistent.

## Prochaine vérification

Relecture par l'intégrateur du SHA de remise, puis lien vers le guide depuis
le README si le coordinateur le souhaite (hors périmètre de cette tâche).
