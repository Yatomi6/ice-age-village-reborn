# T2 — Dialogues et textes de quêtes

**Branche de travail :** `agent/dialogues-quetes`
**Base :** `main` (base commune du worktree).

## Résultat

- Ajout de `tools/quest_dialogues.py`, outil stdlib qui lit les deux tables et
  les `.LANG` sans modifier le cache. Le rapport JSON ne révèle que des
  compteurs ; un export local facultatif nécessite un nouveau dossier situé
  hors du dépôt et du cache.
- Ajout de tests synthétiques sur parsing, liens manquants, couverture,
  signatures de paramètres, export local, troncature et UTF-8 invalide.
- `research/38-dialogues-quetes.md` documente méthode, provenance, résultats
  agrégés par slot, confiance et limites.
- Cache examiné : 1 320 quêtes, 1 518 tâches, 1 504/1 504 liens résolus,
  6 760 clés distinctes et présentes dans les 16 langues. Les textes vides,
  une séquence UTF-8 invalide et les slots non nommés sont rapportés.
- Aucun texte propriétaire, asset ou sauvegarde ajouté ou modifié.

## Commandes et tests

- `python3 -m unittest discover -s tools -p 'test_infra_dialogues.py' -v` —
  6 tests synthétiques réussis.
- `python3 -m unittest discover -s tools -p 'test_infra*.py'` — 36 tests
  réussis.
- `python3 tools/quest_dialogues.py --cache ~/iav-cache` — terminé ; couverture
  et cohérence consignées dans `research/38-dialogues-quetes.md`.
- `./dev agent check` — réussi (code de sortie 0). Avertissements Rust/Clippy
  préexistants dans `Cargo.toml` et `crates/reborn-app/src/main.rs`, non modifiés.

## Limites

- Les numéros de slot sont disponibles pour les 16 fichiers, mais les noms de
  langue ne sont établis que pour les slots documentés dans les recherches
  existantes.
- Le contrôle des paramètres reconnaît les formats `printf` usuels et les
  champs entre accolades ; il ne valide ni la sémantique ni la grammaire.
- Export local non exécuté sur le cache complet afin de ne pas créer une copie
  supplémentaire des textes propriétaires ; le chemin est couvert par un test
  synthétique. Le cache source a été traité en lecture seule.

## Fichiers remis

- `tools/quest_dialogues.py`
- `tools/test_infra_dialogues.py`
- `research/38-dialogues-quetes.md`
- `docs/progress/dialogues-quetes.md`
