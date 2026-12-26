# 35 — Scénarios de validation 1:1 et non-régression

Complète le harnais H1 (`tools/compare_captures.py`, voir
[20-comparison-harness.md](20-comparison-harness.md)) par une suite de
scénarios reproductible : `tools/playthrough_scenarios.py`. Le script utilise
uniquement la bibliothèque standard Python 3, ne fait aucun appel réseau et ne
pilote pas le jeu. Il compare des PNG locaux par paires et produit un rapport
JSON global avec un code de sortie pour la CI.

## Manifeste de scénarios

Le manifeste est un objet JSON UTF-8. Les chemins `original` et `reborn` sont
relatifs au dossier du manifeste. Les nombres non finis (`NaN`, `Infinity`) sont
rejetés. Un champ inconnu ou un manifeste invalide rejette toute la suite
(code 2).

```json
{
  "defaults": {
    "threshold": 8,
    "max_diff_ratio": 0.0,
    "crop": null
  },
  "scenarios": [
    {
      "name": "menu",
      "original": "orig/menu.png",
      "reborn": "client/menu.png",
      "threshold": 0,
      "max_diff_ratio": 0.0,
      "crop": [0, 0, 938, 522]
    },
    {
      "name": "panneau",
      "original": "orig/panneau.png",
      "reborn": "client/panneau.png"
    }
  ]
}
```

- `scenarios` est un tableau non vide. Chaque scénario exige `name`,
  `original` et `reborn`, chaînes non vides ; `name` est unique.
- `threshold` (entier 0..255), `max_diff_ratio` (nombre 0..1) et `crop`
  (`[X, Y, W, H]`, entiers, X/Y ≥ 0, W/H > 0) sont optionnels par scénario et
  héritent de `defaults`.
- Sans `defaults`, les valeurs par défaut sont `threshold = 8`,
  `max_diff_ratio = 0` et `crop = null`. `threshold = 8` reprend le réglage
  historique de H1 pour tolérer de faibles écarts de couleur ; ce n'est pas une
  valeur de gameplay et il n'est pas calibré sur des rendus appariés. Pour
  exiger l'identité RVB, fixer `threshold = 0`.
- Les métriques et la sémantique des seuils sont celles de
  `compare_captures.py` (voir 20-comparison-harness.md).

## Exécution et rapport

```bash
cd_case="$HOME/iav-validation"
bash tools/agent.sh env python3 tools/playthrough_scenarios.py \
  "$cd_case/suite.json" \
  --report "$cd_case/rapport.json" \
  --diff-dir "$cd_case/diffs"
```

- Le rapport JSON est toujours écrit sur stdout (une ligne, clés triées). Cette
  sortie est déterministe pour des entrées et un manifeste identiques.
- `--report` écrit le même JSON dans un fichier ; le chemin ne peut pas être le
  manifeste lui-même.
- `--diff-dir` crée le dossier si besoin et écrit une image de différence par
  scénario comparable, nommée `NN-<nom assaini>.png` (`NN` à partir de 01).
  Elle refuse d'écraser une capture d'entrée.

```json
{
  "schema": 1,
  "scenarios": [
    {
      "crop": null,
      "diff_pixels": 1,
      "diff_ratio": 0.5,
      "height": 1,
      "mae": 2.833,
      "max_diff": 9,
      "max_diff_ratio": 0.0,
      "name": "menu",
      "psnr": 34.3,
      "status": "fail",
      "threshold": 8,
      "width": 2
    }
  ],
  "status": "fail",
  "summary": {"error": 0, "fail": 1, "pass": 0, "total": 1}
}
```

| Code | `status` | Signification |
|---|---|---|
| 0 | `pass` | Tous les scénarios passent. |
| 1 | `fail` | Au moins un scénario dépasse sa limite ou a des dimensions différentes ; aucun en erreur. |
| 2 | `error` | Manifeste invalide, capture illisible/manquante ou erreur d'entrée/sortie. |

Le code global est le maximum des codes individuels (`error` > `fail` > `pass`).
Une erreur sur un scénario n'empêche pas d'évaluer les suivants ; chaque
scénario conserve ses seuils effectifs (`threshold`, `max_diff_ratio`, `crop`).
Un écart de dimensions est un `fail` (comme dans H1). `summary` compte les
statuts et `total` vaut le nombre de scénarios.

## Protocole de validation 1:1 et non-régression

1. Choisir une liste d'états de référence stables (écran titre, menu, village,
   boutique, panneau, etc.) et consigner pour chacun : version de l'APK,
   résolution, langue, état de sauvegarde, actions et instant de capture.
   Stabiliser les animations ou isoler une zone fixe via `crop`.
2. Capturer l'original à sa taille native (Waydroid ou émulateur) et le client
   Reborn au même état et à la même échelle, sans redimensionnement ni bordures
   de compositeur. Utiliser de préférence des PNG opaques non entrelacés.
3. Définir un seuil explicite par scénario. Commencer strict
   (`threshold = 0`, `max_diff_ratio = 0`) pour un écran statique ; relâcher
   seulement avec une justification archivée (anticrénelage, compression,
   police système).
4. Archiver localement hors du dépôt le manifeste, les captures, la commande,
   le SHA Git et le rapport JSON. Le dépôt ne contient aucun asset propriétaire.
5. Pour une non-régression, rejouer la même suite après chaque changement de
   rendu/interface : tout scénario qui passe de `pass` à `fail`/`error` est une
   régression. Pour le 1:1, la référence reste la capture de l'original.

Limites : la comparaison porte sur des fichiers PNG, sans pilotage du jeu ni
gestion de profil colorimétrique ou de composition alpha ; elle ne mesure pas
la dynamique des animations. Les captures réelles original/Reborn restent à
constituer, les tests automatisés utilisent uniquement des images synthétiques.

## Tests

```bash
bash tools/agent.sh env python3 -m unittest discover -s tools -p 'test_infra*.py'
```

Les tests de `tools/test_infra_compare.py` couvrent l'identité, les seuils par
scénario, l'héritage des valeurs par défaut, le recadrage, le rapport JSON
déterministe, le code de sortie, les erreurs par scénario et les manifestes
invalides sur des images synthétiques temporaires.
