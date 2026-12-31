# Consigne · lot `b7-croix-3` — la croix de fermeture de la boutique, comparée à l'image

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-b7-croix-2.md` (lot **intégré**) et `research/240-b7-croix-2.md`.

## Le retour du propriétaire (essai du 31 décembre, après `1543bef`)

> « Ce n'est **toujours pas bon** » — la croix de fermeture de la boutique
> (écart **B7**).

L'original montre, **en haut à droite, à cheval sur le coin du panneau P19** :
un **bouton rond blanc** (disque) portant une **croix rouge épaisse**, dessiné
**au-dessus de tout**. Référence (hors dépôt) :
`/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_17-29-27-waydroid.png`
(1914 × 1048) — écran `SHOP`.

## Ce qui est acquis

- la croix est la **fiche 5** de `19_019` : id 12, `x 919`, `y 52`, parent 95,
  planche **`28_000`**, frame **12** (54 × 54 : carré rouge + croix blanche),
  frame appuyée **32** ;
- **fiche 82** (`28_002` frame 102) = l'**anneau blanc** posé par-dessus la
  croix (lot -2) → bouton rond ;
- ordre de dessin corrigé : la fiche 5 sort de `STATIC_ROWS` et est peinte en
  dernier ; zone cliquable en disque (`disc_hit`, `Release::Close`).

## Ce qu'il faut faire — comparer NOTRE image à la référence

1. **Capturer notre boutique** (écran virtuel, invisible) :
   ```bash
   eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
   REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
   sleep 10
   import -window root /tmp/shop.png
   bash tools/infra/ecran-virtuel.sh stop
   ```
   Recadrer le **coin haut droit** de P19.
2. **Comparer à la référence** : boîte du bouton (x, y, diamètre), position de
   la croix, **couleurs** (disque blanc ? croix rouge ? contour ?), ombre
   éventuelle, et débordement par rapport au coin du panneau. Tableau
   `élément → référence → chez nous → écart px` (± n px).
3. **Corriger** ce que la comparaison montre : la fiche/l'ordre/la frame à
   utiliser, la position, ou le remplacement par ce que la source dit vraiment
   (cherche une fiche de « croix ronde » dans `19_019` — frames candidates,
   bounds, couleurs). **Aucune valeur inventée** : si la source manque,
   `UNKNOWNS` chiffré.
4. Test déterministe de la position/taille retenues.

⚠️ Ne casse pas : P19 et ses cartes, les soldes, la barre du HUD (même si elle
passe à Codex), la réplique de Sid, la marche, la caméra, l'achat du bébé.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/251-b7-croix-3.md` et **commite après chaque
  étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
grep -n "CROSS\|frame 12\|disc_hit\|82" crates/reborn-app/src/loading/market.rs | head -20
magick /home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_17-29-27-waydroid.png \
  -crop 400x300+1450+60 +repage /tmp/croix-ref.png && magick identify /tmp/croix-ref.png
```

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/market.rs`, `research/251-b7-croix-3.md`,
`docs/progress/relais-b7-croix-3.md`.

**Interdits** : tout le reste.

## Livrables

`cargo test --locked -p reborn-app market` pendant le travail ;
**`./dev check`** une seule fois à la fin ; **ne pousse pas, ne fusionne pas**.
Termine par : SHA complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
