# Relais · lot `v2-ombres-2` (écart V4 : ombre des oiseaux)

**État : l'ombre est trouvée, la valeur manquante aussi, l'affichage est fait.**

## Résultat

- `00713b44` dessine **deux fois** : `0x613d00` l'oiseau, `0x613df0` l'ombre
  (même sprite, même animation, teinte `(0.1372549, 0, 0.2196078)`).
- Le décalage vaut `v × 300.0 × zoom` ; `v = [*(0x1882358)+0x38]` = la case
  statique `0x18ac320` = `DAT_019ac320`, la constante « monde » de
  `world_zoom()`. Rien n'est inventé : la valeur est dans le fichier.
- L'alpha de l'ombre vient de `[this+0x244]` : `≥ -200` → 100, `≤ -400` → 0,
  sinon `(d + 400) × 0,5`.
- `birds.rs` : `SHADOW_TINT`, `SHADOW_DROP`, `shadow_alpha()` + test.
  `village.rs` : second `Item` par oiseau, composé et peint teinté avant le
  reste (aucune autre couche touchée).

## Commandes

```bash
cargo test --locked -p reborn-app birds   # 4 tests ok
./dev check
```

## Limites

- L'alpha de l'ombre réutilise `dy = world[1] − borne basse`, la même grandeur
  que `Bird::alpha()` (`00713830`) ; l'écart absolu avec le champ brut
  `this+0x244` n'est pas mesuré.
- Le rendu n'a pas été comparé à une capture de l'original (pas de lancement
  graphique ici) : l'essai du propriétaire reste la validation.
