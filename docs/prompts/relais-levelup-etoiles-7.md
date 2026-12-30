# Consigne · lot `levelup-etoiles-7` — la mesure est peinte mais l'écran ne change pas

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-levelup-etoiles-6.md` (54 lignes, lot **intégré**) et
`research/214-levelup-etoiles-6.md` (58 lignes).

## Le retour du propriétaire (essai du 30 décembre, après `5889dc1`)

> « Je ne vois pas les changements. »

Le lot -6 a pourtant remplacé la géométrie par la mesure (`measured_box`,
`measured_px`, `fit_frame`, `paint_measured_backdrop` — intérieur bleu
`(41,172,255)` 1424 × 605 = **78,05 % × 62,21 % ancré en bas**, 5 cartes,
titre, bouton, `hit` du bouton `CONTINUE`), avec 27 tests verts. À l'écran :
rien.

## Ce qu'il faut faire — trouver pourquoi le rendu mesuré n'arrive pas à l'écran

1. **Le chemin de dessin est-il pris ?** Instrumente (journal temporaire, retiré
   ensuite) : dans `level_up.rs`, dis si `draw` est appelé, si `measured_box`
   rend `Some` pour le panneau, si `paint_measured_backdrop` est exécuté, et
   quelles boîtes il utilise. Une seule ligne par étape, pas d'inondation.
2. **Le panneau est-il bien celui de `0xb` ?** Vérifie que c'est
   `level_up::LevelUp::draw` qui peint l'écran observé — et non une autre
   couche (P0, `hud.rs`) qui peindrait par-dessus ou avant.
3. **Compare les images** : capture ton client pendant la montée de niveau
   (`xvfb-run -a -s "-screen 0 1280x720x24"`, `magick import -window root`, hors
   dépôt) et mesure la boîte du panneau : elle doit valoir 78,05 % × 62,21 % du
   viewport, ancrée en bas. Si elle diffère, dis où est l'écart.
4. **Corrige** ce que l'instrumentation montre (mauvais appel, `None`, écrasement
   par une autre couche, mauvaise échelle) et teste-le.

⚠️ Ne casse pas : le panneau 0xb par-dessus P0, la barre du HUD, la réplique de
Sid, la marche, la caméra, l'achat du bébé.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/217-levelup-etoiles-7.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
grep -n "measured_box\|paint_measured_backdrop\|MEASURED_PANEL" crates/reborn-app/src/loading/level_up.rs | head -20
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/level_up.rs`, `research/217-levelup-etoiles-7.md`,
`docs/progress/relais-levelup-etoiles-7.md`.

**Interdits** : tout le reste.

## Livrables

`cargo test --locked -p reborn-app level_up` pendant le travail ;
**`./dev check`** une seule fois à la fin ; **ne pousse pas, ne fusionne pas**.
Termine par : SHA complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
