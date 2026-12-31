# Consigne · lot `v2-ombres-3` — l'ombre est calculée mais on ne la voit pas

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-v2-ombres-2.md` (31 lignes, lot **intégré**) et
`research/227-v2-ombres-2.md` (41 lignes).

## Le retour du propriétaire (essai du 30 décembre, après `fc8cbbd`)

> « Je n'ai pas vu les ombres. »

Le lot -2 a trouvé le mécanisme (c'est solide) et l'a codé :

- `00713b44` dessine **deux fois** : `0x613d00` l'oiseau, `0x613df0` l'ombre —
  même sprite, même animation, teinte `(0.1372549, 0, 0.2196078)` ;
- décalage `v × 300.0 × zoom` avec `v = DAT_019ac320` (la constante « monde »
  de `world_zoom()`) ;
- alpha `this+0x244` : `≥ -200` → 100, `≤ -400` → 0, sinon `(d + 400) × 0,5` ;
- `birds.rs` : `SHADOW_TINT`, `SHADOW_DROP`, `shadow_alpha()` ; `village.rs` :
  second `Item` par oiseau, « **composé et peint teinté avant le reste** ».

## Les trois suspects à vérifier, dans cet ordre

1. **L'ordre de dessin** (le plus probable) : si l'ombre est poussée **avant le
   reste** (terrain, parcelles, eau…), elle passe **derrière** le sol et devient
   invisible. Dans le binaire, l'ombre est le **second rendu de la même
   fonction**, donc au même rang dans la liste triée que l'oiseau, juste après
   lui — pas en tête de liste. Corrige : l'ombre doit être dessinée **après** le
   terrain et **juste avant/avec** son oiseau, à sa clé de tri.
2. **L'alpha** : `shadow_alpha()` réutilise `dy = world[1] − borne basse` (la
   grandeur de `Bird::alpha()`) au lieu du champ brut `this+0x244`. Vérifie que
   la valeur ne tombe pas à **0** en vol normal (ce qui rendrait l'ombre
   invisible). Compare le champ réel et la formule `≥ -200 → 100`,
   `≤ -400 → 0`, sinon `(d + 400) × 0,5` : donne les valeurs obtenues.
3. **La teinte / la taille** : la teinte `(35, 0, 56)` est très sombre — vérifie
   qu'elle est bien appliquée en **multiplicatif** sur le sprite et non en
   remplacement (sinon l'ombre est un aplat noir ou invisible), et que l'échelle
   est la même que l'oiseau.

## Ce qu'il faut livrer

L'ombre **visible** au sol sous chaque oiseau, avec un test déterministe qui
fixe l'**ordre** (l'ombre est après le terrain), l'alpha (valeur non nulle en
vol) et la teinte. Ce qui reste non établi : `UNKNOWNS` chiffré.

⚠️ Ne casse pas : le vol des oiseaux, la marche, la caméra, le HUD, le fond de
la boutique, la réplique de Sid.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/230-v2-ombres-3.md` et **commite après chaque
  étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
grep -n "SHADOW_TINT\|shadow_alpha\|SHADOW_DROP" crates/reborn-app/src/loading/*.rs | head
grep -n "shadow" crates/reborn-app/src/loading/village.rs | head -20
python3 tools/cases.py --addr 0x713b44 --show --lines 40
```

Dump : `~/tmp/reborn-exports/all.txt`.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`, `birds.rs`,
`research/230-v2-ombres-3.md`, `docs/progress/relais-v2-ombres-3.md`.

**Interdits** : tout le reste.

## Livrables

`cargo test --locked -p reborn-app birds` pendant le travail ; **`./dev check`**
une seule fois à la fin ; **ne pousse pas, ne fusionne pas**. Termine par : SHA
complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
