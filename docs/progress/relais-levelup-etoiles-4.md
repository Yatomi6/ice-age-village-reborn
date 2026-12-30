# Relais — `levelup-etoiles-4`

[Source et mesure](../../research/171-levelup-etoiles-4.md).

## Résultat : la mesure est impossible, faute de capture de l'original

Le lot n'a **rien codé** (règle d'or, consigne §4). Les 28 captures du 26 décembre
(`screenshots/` du dépôt principal) et les 280 de `~/Pictures/Screenshots/` ont été
balayées par couleur puis relues en planche-contact : **aucune ne montre le panneau
`0xb`** (montée de niveau). Elles couvrent le village, la boutique, la nurserie,
l'inventaire, les collections, le panneau `VIP`, la boutique de pièces, le monde et des
publicités.

## Ce que le lot suivant doit demander au propriétaire

Une capture de l'original **pendant** l'ouverture du panneau `0xb`, idéalement en
960 × 600 (le canevas logique mesuré au lot 3 est 1024 × 640 pour un écran 960 × 600).
Sans elle, toute valeur écrite dans `level_up.rs` serait inventée.

## Mesure prête à l'emploi (hors dépôt)

```bash
magick capture.png -resize 160x100\! -fx \
  "(abs(r-0.9216)<0.09 && abs(g-0.6980)<0.09 && abs(b-0.3490)<0.09)?1:0" \
  -format "%[fx:int(mean*w*h+0.5)]" info:   # orange LEVEL/chiffres
```
Même filtre en changeant le triplet pour le crème `(229,220,190)` du fond `30_001`, le
bleu `(65,162,223)` des étoiles, puis `magick capture.png -resize 64x30\! txt:-` pour
lire une carte de couleurs et relever les boîtes au pixel.

## Entrées `UNKNOWNS` à ajouter (fichier de l'intégrateur)

- **`0xb` — aucune capture de référence** : le panneau de montée de niveau n'a jamais été
  capturé sur l'original. Manquent : position et taille réelles du panneau à l'écran, part
  de l'écran couverte, boîtes de `LEVEL`, des chiffres, de la planche, de `CONTINUE`, des
  étincelles, et **existence ou non d'éléments bleus**.
- **`0xb` — étincelles `24_001`** : les 11 fiches du modèle n'ont aucune confirmation
  visuelle ; positions et nombre affichés restent non mesurés.
- **`0xb` — étoiles bleues** : aucun émetteur dans le dump (six recherches négatives du
  lot 3) et aucun pixel bleu observable sans capture. À trancher par une capture de
  l'original.
