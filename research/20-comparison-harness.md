# 20 — Harnais de comparaison des captures

Décision du 26 décembre 2026, action 3 du plan `18-plan-decompilation-1to1.md`.
Le script Python 3 utilise uniquement la bibliothèque standard. Il lit des PNG
locaux. Les captures, manifestes, différences et rapports restent hors Git.

## Comparer une paire

Depuis la racine du worktree, avec un répertoire privé déjà créé dans
`$HOME/iav-validation`, lancer par exemple

```bash
cd_case="$HOME/iav-validation"
bash tools/agent.sh env python3 tools/compare_captures.py \
  "$cd_case/original.png" "$cd_case/reborn.png" \
  --threshold 8 --max-diff-ratio 0 --diff "$cd_case/diff.png" \
  > "$cd_case/report.json"
```

Le script écrit un unique objet JSON sur stdout. Conserver le code de sortie
de la commande avant de lire le rapport.

| Code | `status` | Signification |
|---|---|---|
| 0 | `pass` | Chaque paire respecte la limite. |
| 1 | `fail` | Limite dépassée ou dimensions différentes, même avec un recadrage. |
| 2 | `error` | Arguments, scénario, PNG ou opération de fichier invalides. |

**Changement de comportement** — auparavant toute paire de même taille
renvoyait 0. Pour conserver cette tolérance, passer `--max-diff-ratio 1`.

## Seuils et mesures

- `--threshold` est un entier de 0 à 255. Un pixel diverge si le plus grand
  écart absolu sur R, V ou B dépasse **strictement** ce seuil. La valeur 8
  reprend le réglage historique de l'outil pour tolérer de faibles variations
  de couleur. Elle n'a pas été calibrée sur des rendus appariés.
- `--max-diff-ratio` est une fraction de 0 à 1. La paire passe si
  `diff_pixels / (width × height)` est **inférieur ou égal** à cette limite,
  avant arrondi. Par défaut, 0 interdit tout pixel au-delà du seuil.
  Pour exiger l'identité RVB, utiliser `--threshold 0 --max-diff-ratio 0`.
  Pour tolérer jusqu'à 1 % de pixels divergents, passer `--max-diff-ratio 0.01`.
  Ces choix sont des critères de test, sans valeur de gameplay.
- `--crop X,Y,W,H` sélectionne le même rectangle dans les deux images après
  contrôle des dimensions. Origine en haut à gauche, coordonnées positives
  ou nulles, largeur et hauteur strictement positives, aucun débordement.
- `--diff` écrit la zone comparée en PNG, y compris si la limite est dépassée.
  Les pixels divergents sont rouges. Ailleurs, chaque canal de la référence
  est divisé par trois, arrondi vers le bas. Utiliser un fichier de sortie dédié.

Le rapport rappelle `threshold`, `max_diff_ratio` et `crop` (tableau ou `null`).
Pour chaque paire comparable, `width` et `height` portent sur la zone mesurée.
`diff_pixels` donne le compte exact et `diff_ratio` la fraction arrondie à
5 décimales. Toutes les valeurs RVB de la zone contribuent à `max_diff`,
à l'erreur absolue moyenne par canal `mae` (3 décimales) et au `psnr` en dB
(10 log₁₀ de 255² divisé par l'erreur quadratique moyenne, 2 décimales,
chaîne `"inf"` si identité). Une erreur comporte `error`. En cas de tailles
différentes, `original` et `reborn` indiquent chacun [largeur, hauteur].

## Rejouer un scénario

Enregistrer par exemple ce tableau dans `$HOME/iav-validation/steps.json`.
Chaque étape exige ces trois chaînes non vides et un nom unique. Les chemins
relatifs partent du dossier du manifeste.

```json
[
  {"name":"ouverture","original":"orig/01.png","reborn":"client/01.png"},
  {"name":"panneau","original":"orig/02.png","reborn":"client/02.png"}
]
```

```bash
bash tools/agent.sh env python3 tools/compare_captures.py \
  --scenario "$HOME/iav-validation/steps.json" --threshold 0 \
  > "$HOME/iav-validation/results.json"
```

Le tableau `steps` du rapport conserve l'ordre des étapes et leurs noms.
Une capture manquante produit une erreur à son étape et les suivantes sont
évaluées. Le code global est le maximum des codes individuels. Un manifeste
invalide rejette le scénario entier. Les seuils et le recadrage sont communs.
Pour produire un `--diff`, relancer la paire concernée seule.

## Suite de scénarios (H2)

Pour plusieurs scénarios avec des seuils propres, utiliser
`tools/playthrough_scenarios.py` et son manifeste décrit dans
[35-validation-1to1.md](35-validation-1to1.md). Le script réutilise les
fonctions de ce module, ajoute un rapport global `summary` et conserve les
codes de sortie 0/1/2 (maximum des scénarios). Le protocole de validation et de
non-régression y est détaillé.

## Protocole et vérification

1. Consigner versions, résolution, langue, état initial, actions et instant de
   capture pour chaque étape. Stabiliser les animations ou isoler une zone fixe.
2. Capturer l'original à sa taille native (Waydroid ou émulateur), puis le
   client au même état et à la même échelle (par exemple avec `grim`).
   Exclure les bordures du compositeur. Aucun redimensionnement automatique.
3. Utiliser des PNG non entrelacés 8 bits par canal, RVB, RVBA, gris avec
   ou sans alpha, ou indexés. Comparaison des octets RVB sans gestion de
   profil colorimétrique ni composition alpha. Préférer des captures opaques.
4. Archiver localement les entrées, la commande, le SHA et le rapport.
   Le scénario rejoue les comparaisons de fichiers, sans piloter le jeu.

Contrôles locaux H1 sur les références 938 × 522 de `~/apks`, réglages par
défaut, avec `iav_screen.png` comme première image.

| Seconde image | Pixels divergents | Fraction | MAE | PSNR | Code |
|---|---:|---:|---:|---:|---:|
| `iav_screen.png` | 0 | 0 | 0 | inf | 0 |
| `iav_screen_xp.png` | 79 274 | 0,1619 | 5,86 | 20,94 | 1 |

Ces deux contrôles vérifient le calcul. La fidélité du client reste à mesurer
sur des paires original/Reborn du même écran. Les tests automatisés sont
indépendants de ces fichiers.

```bash
bash tools/agent.sh env python3 -m unittest discover -s tools -p 'test_infra_compare.py'
```
