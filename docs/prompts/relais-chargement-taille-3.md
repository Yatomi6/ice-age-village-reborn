# Consigne · lot `chargement-taille-3` — chargement : dimensions et police

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-chargement-taille-2.md` (41 lignes, lot **intégré**) et
`research/234-chargement-taille-2.md` (37 lignes).

## Le retour du propriétaire (essai du 31 décembre, après `7f1ab7a`)

> « Ce n'est toujours pas bon au niveau des **dimensions** et de la **police**,
> etc. Voici l'image de référence :
> `/home/yatomi/Pictures/Screenshots/screenshot-2026-12-31_19-23-47-waydroid.png` »

La référence est **hors dépôt**, 1914 × 1048, viewport actif `x 25..1888` : c'est
l'écran de **chargement** de l'original (avec le village derrière).

## Ce que le lot -2 a fait

- Géométrie en **fraction de largeur** tirée de la capture précédente :
  barre 44,096 % × 1,149 %, coins 0,157 %, marge basse 1,411 %, écart ligne de
  base 1,724 %, **corps de texte 20,5 px = 1,071 %** ;
- il a capturé **son propre écran** (fenêtre 1920 × 1080) : la barre donnait
  846 × 22 px à 27 px du bas (capture à 2 px près), mais **le texte ne faisait
  que 591 px de large : 1,47× trop petit** → il a porté `TEXT_SIZE_RATIO` de
  13,5 à 20,5 px.

## Ce qu'il faut faire — mesurer NOTRE écran contre la nouvelle référence

1. **Capture ton écran de chargement** avec la recette validée :
   ```bash
   REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
   sleep 8
   GEOM=$(bash tools/infra/fenetre-jeu.sh 1280x720)
   grim -g "$GEOM" /tmp/chargement-nous.png
   ```
   (Le chargement dure 1 s : relance plusieurs fois, ou utilise le repli hors
   écran de `docs/progress/captures-ecran.md` — test ignoré + `REBORN_TEST_CAPTURE`.)
2. **Tableau comparatif** (ramené au canevas 960 × 640, ± n px) : boîte de la
   **barre** (x, y, largeur, hauteur), de son **remplissage**, du **bandeau**,
   et de la **ligne de texte** (x0, x1, hauteur de capitale, interligne).
   Compare à la nouvelle référence.
3. **La police** : identifie celle que l'original emploie pour ce texte — ce
   n'est pas forcément la bitmap `1_000`/`1_001` utilisée aujourd'hui par
   `ecran_demarrage.rs` (compare les formes, la hauteur de capitale, la largeur
   de la ligne ; cherche dans le cache une autre police ou une autre table de
   glyphes, ou une police système Android). Cite la source.
4. **Corrige** tailles, positions et police ; test déterministe (largeur de la
   barre, hauteur de capitale, largeur de la ligne de texte) pour deux tailles
   d'écran.
5. Ce qui reste non établi : `UNKNOWNS` chiffré, **aucune valeur inventée**.

⚠️ Ne casse pas : les phases Gameloft → studios → chargement → P55, les durées
minimales, l'image studios et la progression de la barre.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`).
- Écris 5 lignes dans `research/239-chargement-taille-3.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
magick identify /home/yatomi/Pictures/Screenshots/screenshot-2026-12-31_19-23-47-waydroid.png
magick /home/yatomi/Pictures/Screenshots/screenshot-2026-12-31_19-23-47-waydroid.png \
  -crop 1914x200+0+848 +repage -resize 100x10\! txt:- | head -20
grep -n "TEXT_SIZE\|loading_metrics\|TEXT_SIZE_RATIO" crates/reborn-app/src/loading/ecran_demarrage.rs | head
```

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/ecran_demarrage.rs`,
`research/239-chargement-taille-3.md`,
`docs/progress/relais-chargement-taille-3.md`.

**Interdits** : tout le reste.

## Livrables

`cargo test --locked -p reborn-app demarrage` pendant le travail ;
**`./dev check`** une seule fois à la fin ; **ne pousse pas, ne fusionne pas**.
Termine par : SHA complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
