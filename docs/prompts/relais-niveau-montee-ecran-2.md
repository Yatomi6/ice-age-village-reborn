# Consigne · lot `niveau-montee-ecran-2` — éléments mal placés et mal dimensionnés, étoiles bleues absentes

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-niveau-montee-etoiles.md` (61 lignes, lot **intégré**) et
`research/228-niveau-montee-etoiles.md` (110 lignes).

## Le retour du propriétaire (essai du 30 décembre, après `cdecbc8`)

> « C'est toujours mauvais : les différents éléments de l'interface sont **mal
> positionnés** et de **mauvaises tailles**, et il n'y a **toujours pas les
> étoiles bleues** comme il faut. »

La référence est la capture de l'original fournie le 30 décembre (1914 × 1048,
viewport actif `x 25..1888`). Les bandes mesurées sont dans `research/208` et
codées dans `level_up.rs` (`MEASURED_PANEL`, `MEASURED_TITLE`,
`MEASURED_CONTINUE`, `MEASURED_CARDS`, `MEASURED_TITLE_WORD`,
`MEASURED_TITLE_DIGIT`, `MEASURED_STARS`), appliquées par `measured_px(band,
width, height)` puis `fit_frame`.

## Ce qui n'a jamais été fait : comparer NOTRE rendu à la référence

Les lots 5, 6, 7 et étoiles n'ont **jamais** capturé notre écran : ils ont mesuré
la référence et supposé que l'application des bandes suffisait.

Sur cette machine un serveur X tourne (`DISPLAY=:0`, pas de `xvfb-run`) :

```bash
DISPLAY=:0 bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 \
  ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 5; DISPLAY=:0 magick import -window root /tmp/levelup-nous.png
```

(Si la montée de niveau n'est pas atteignable, utilise le test graphique de
`level_up` existant, ou le harnais `REBORN_TEST_CACHE` de
`tests_mesure_capture` : le but est d'obtenir **une image de notre écran**.)

## Ce qu'il faut faire

1. **Obtenir l'image de notre écran** de montée de niveau, puis mesurer
   **élément par élément** : boîte du panneau, titre `LEVEL`, chiffres, les 5
   cartes, le bouton `CONTINUE`, les étincelles. Tableau `élément → mesuré sur
   la référence → mesuré chez nous → écart en px`.
2. **Trouver la cause de l'écart** : `measured_px` multiplie par `width`/`height`
   **logiques** (largeur dérivée du rapport d'aspect, hauteur 640) alors que la
   référence est en pixels écran ; `fit_frame` étire la frame du sprite dans la
   boîte mesurée. Vérifie la conversion (`unit`), l'ordre largeur/hauteur des
   bandes, et si `MEASURED_*` a été relevé sur le **viewport** (1863 × 1048) ou
   sur l'image entière (1914 × 1048). Corrige la ou les erreurs de conversion.
3. **Les étoiles bleues** : le lot précédent a montré que `FUN_0073de04` est un
   **halo de widget** (8 quads, côté = `f = 2 × DAT_019ac320 × UI+0x11e50`), pas
   le fond du panneau — mais le lot a tout de même peint les étincelles avec la
   teinte bleue `(41,172,255)` et dessiné les boîtes de `36_004` anims 9/10/11.
   Vérifie ce qui est **réellement peint** sur ton image : y a-t-il des étoiles
   bleues, à quelle position ? Si elles sont peintes mais invisibles ou hors
   cadre, corrige ; si la source manque (émetteur du fond bleu, `DAT_019ac320`,
   texture `UI+0xb60`), `UNKNOWNS` chiffré, **aucune valeur inventée**.
4. **Ne réinvente pas** de plein écran : la géométrie reste la mesure.

⚠️ Ne casse pas : le panneau 0xb par-dessus P0, la barre du HUD, la réplique de
Sid, la marche, la caméra, l'achat du bébé.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`).
- Écris 5 lignes dans `research/231-niveau-montee-ecran-2.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/level_up.rs`, `research/231-niveau-montee-ecran-2.md`,
`docs/progress/relais-niveau-montee-ecran-2.md`.

**Interdits** : tout le reste.

## Livrables

`cargo test --locked -p reborn-app level_up` pendant le travail ;
**`./dev check`** une seule fois à la fin ; **ne pousse pas, ne fusionne pas**.
Termine par : SHA complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
