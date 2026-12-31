# Relais · lot `v2-ombres-2` (écart V4 : ombre des oiseaux)

**État : l'ombre est dans le binaire (second rendu du Critter) ; il manque un seul
facteur pour la placer. Aucun code d'affichage ajouté.**

## Ce qui est établi

- `00713b44` fait **deux** rendus (`0x756964` appelé en `0x613d00` puis en
  `0x613df0`), contrairement à ce que disait le relais précédent : le premier
  dessine l'oiseau, le second dessine l'ombre.
- L'ombre est le **même sprite, même animation**, avec la teinte
  `(0.1372549, 0.0, 0.2196078)` (`.rodata` `0x15743a8` / `0x15743ac`) et une
  alpha tirée de `[this+0x244]` : `≥ -200` → 100, `< -400` → 0, entre les deux
  `(drift + 400) × 0.5`.
- Elle est posée à `x = node.x`, `y = node.y + v × 300.0 × zoom`
  (`[0x1558658]` = 300.0), puis la teinte revient à `(1,1,1)` et l'alpha à 255.
- La teinte passe par `0x756608(node,r,g,b)` → `0x68e550` qui écrit
  `r,g,b` en `[objet+0x248]`, `[+0x24c]`, `[+0x250]` et lève `[+0x31a]`.

## Ce qui manque (une seule valeur)

`v = [*(0x1882358) + 0x38]` : la case se relocalise vers `0x18ac2e8`, en `.bss`,
donc valeur posée à l'exécution — illisible dans `libiceage.so`. Elle sert aussi
d'échelle au critter de type 2 (`v × zoom × 4.0`).

Et le rendu client n'a pas de teinte par item : `reborn-render` expose
`Item.effect.alpha` seulement ; il faudrait peindre l'ombre avec un
`Color { r: 35, g: 0, b: 56, .. }` comme `companion.rs` le fait pour ses textes.

## Retrait

Le lot précédent ajoutait une créature « type 1, animation 4 » tirée une fois
sur trois : c'est une **autre** créature (elle remplace l'oiseau), pas l'ombre.
Annulé par `673e301`.

## Prochaine étape utile

Trouver `v` : soit par une capture de l'original (distance verticale oiseau →
ombre en pixels, divisée par `300 × zoom`), soit en lisant la valeur en `.bss`
dans un dump mémoire de l'application d'origine.
