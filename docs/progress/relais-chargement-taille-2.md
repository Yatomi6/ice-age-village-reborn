# Relais · lot `chargement-taille-2`

## Ce qui a été fait

- La géométrie du chargement est une **fraction de la largeur d'écran**
  (`loading_metrics`), mesurée sur la **capture de l'écran de chargement de
  l'original** fournie par le propriétaire (1914×1048, research/234) :

| Grandeur | Mesure sur la capture | Fraction |
|---|---|---|
| Barre (x 534→1377, y 999→1020) | 844 × 22 px | 44,096 % / 1,149 % |
| Coins | ~3 px | 0,157 % |
| Marge sous la barre | 27 px | 1,411 % |
| Écart ligne de base → barre | 34 px | 1,724 % (0,862 % + 0,862 %) |
| Texte (x 519→1384) | 866 px de large, bande 14 px | corps 20,5 px → 1,071 % |

- **Vérification à l'écran** : le client a été lancé et capturé (`grim`,
  fenêtre 1920×1080). La barre donnait 846 × 22 px à 27 px du bas, soit la
  capture à 2 px près. Le texte, lui, ne faisait que 591 px de large : **1,47×
  trop petit**, d'où le `TEXT_SIZE_RATIO` porté de 13,5 px (12 sp × 1,125) à
  20,5 px. Rien d'autre n'a changé : phases Gameloft → studios → chargement →
  P55, durées minimales, image studios et progression de la barre sont intacts.

## Commandes

```bash
cargo test --locked -p reborn-app demarrage   # 8 passed
./dev check
```

## Limites

- Le nouveau corps de texte est **calculé** depuis la mesure du rendu précédent
  (591 px à 14 px → 886 px à 21 px) ; la nouvelle capture d'écran n'a pas pu être
  refaite (la fenêtre du client n'est plus revenue au premier plan sous
  Hyprland). À confirmer visuellement.
- La **barre** est validée à l'écran contre la capture (≤ 2 px d'écart).
- Le panneau sombre translucide derrière le texte sur la capture n'est pas
  reproduit : `loading_overlay` est étiré plein écran.
- Un seul relevé, à 1914 px de large : le rayon des coins reste précis à ±1 px,
  et notre fenêtre (ratio 1,60) n'a pas le ratio de l'original (1,83).
