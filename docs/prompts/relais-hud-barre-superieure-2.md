# Consigne · lot `hud-barre-superieure-2` — la barre ne ressemble toujours pas à l'original

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-hud-barre-superieure.md` (6 lignes) et
`research/244-hud-barre-superieure.md` (7 lignes : la mesure du lot précédent).

## Le retour du propriétaire (essai du 31 décembre, après `72fdddc`)

> « Ça n'a **toujours rien à voir** avec le jeu original. »
> Référence : `/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_22-48-26-waydroid.png`
> (1455 × 110).

Le lot précédent concluait « les positions de table concordent, seul l'avatar
diffère » — la comparaison était faite **par boîtes de table** et en masque
global, pas en image. Le propriétaire voit autre chose : c'est le **rendu**
lui-même qui ne ressemble pas.

## Ce qu'il faut faire — comparer les IMAGES, zone par zone

1. **Capturer notre barre** au niveau 2 (écran virtuel, invisible) :
   ```bash
   eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
   REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
   sleep 10
   import -window root /tmp/shot.png
   bash tools/infra/ecran-virtuel.sh stop
   ```
   Recadrer la bande du haut (`/tmp/shot.png -crop <largeur>x<hauteur>+0+0`).
   Si le niveau 2 est long à atteindre, utilise le repli hors écran de
   `docs/progress/captures-ecran.md` (test ignoré + `REBORN_TEST_CAPTURE`).
2. **Mettre les deux bandes côte à côte** (redimensionnées au même `unit`) et
   **décrire chaque zone** : plaque de gauche (forme, couleur, contour, position
   et taille de l'icône), barre des pièces, barre des glands, boutons « + »
   (ronds ? leur couleur, leur taille), étoile de niveau, plaque VIP, avatar,
   **textes** (police, taille, couleur, contour) et **fond** (dégradé ? bord
   arrondi ? ombre ?).
3. **Lister les différences** une par une avec, pour chacune : ce que montre la
   référence, ce que montre notre image, et ce que dit la source (fiche,
   planche, frame, palette). **C'est cette liste qui manque depuis six lots.**
4. **Corriger** ce qui est sourçable (frame, position, taille, palette, police,
   ordre de dessin). Pour chaque correction : provenance + test déterministe.
5. Ce qui n'est pas établi : `UNKNOWNS` chiffré — **aucune valeur inventée**.

⚠️ Ne casse pas : la barre absente avant la boutique et pendant « clique
l'habitat », le panneau 0xb par-dessus P0, la réplique de Sid, la marche, la
caméra, l'achat du bébé.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/247-hud-barre-superieure-2.md` et **commite
  après chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
grep -n "BAR_ROWS\|bar_position\|bar_paint_scale\|bar_bounds_paint" crates/reborn-app/src/loading/hud.rs | head -20
python3 tools/cases.py --addr 0x55e500 --show --lines 60
magick /home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_22-48-26-waydroid.png -resize 120x9\! txt:- | head -12
```

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`, `research/247-hud-barre-superieure-2.md`,
`docs/progress/relais-hud-barre-superieure-2.md`.

**Interdits** : tout le reste.

## Livrables

`cargo test --locked -p reborn-app hud` pendant le travail ; **`./dev check`**
une seule fois à la fin ; **ne pousse pas, ne fusionne pas**. Termine par : SHA
complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
