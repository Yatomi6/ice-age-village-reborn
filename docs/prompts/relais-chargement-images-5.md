# Consigne · lot `chargement-images-5` — l'écran studios ne se voit pas

Worktree `agent/chargement-images-5`, créé sur `main` = `9524618`. Tranche 1
(démarrage) ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md`, `docs/progress/relais-chargement-images-4.md`
(45 lignes) et `research/168-chargement-images-4.md` §« preuve AXML ».

## Le retour du propriétaire (essai du 30 décembre, après `580d40d`)

> « c'est mieux, on a de nouveau le **logo Gameloft** bien, mais **pas le logo
> skydive juste après**, et **l'image de chargement semble bien**. »

Deux écrans sont donc validés : Gameloft (dégradé + `gameloft_logo.png`,
`CENTER_CROP`) et le chargement (Sid + bande + barre). **Reste l'écran studios**
(`splash/logo.png` = `data_downloader_spash_logo.png`), entre les deux : il
passe mais **ne se lit pas**.

## Pourquoi — l'hypothèse à vérifier en premier

L'image studios est **1000 × 625 dont le contenu opaque n'occupe que
568 × 188**, à `x 216..784`, `y 220..408` (mesuré ici :
`magick logo.png -crop 568x188+216+220 -format "%[fx:mean.a]"`). Le code actuel
(`crates/reborn-app/src/loading/ecran_demarrage.rs`, `draw_studios`) met
**l'image entière** à 50 % de la hauteur de l'écran : le contenu visible tombe
donc à ~15 % de la hauteur (≈ 78 px sur une fenêtre de 522 px), noyé dans du
blanc. C'est exactement ce qui se lit comme « pas de logo » (le lot 3
recadrait sur la boîte opaque, le lot 4 a retiré ce recadrage).

**Et la source dit quoi faire** : le lot 4 a lu l'AXML —
`res/layout/gi_layout_logo.xml` référence `data_downloader_spash_logo` avec
**`scaleType = 6` = `CENTER_CROP`** (même traitement que le `CENTER_CROP`
historique du logo Gameloft). Applique donc le `CENTER_CROP` de l'original :

```text
scale = max(screen_w / 1000, screen_h / 625)
dest  = (1000 × scale, 625 × scale), centré, fond blanc
```

À 960 × 600 cela donne `scale = 0,96` : l'image remplit l'écran, le contenu
montre les logos sur ~30 % de la hauteur, centrés. C'est la géométrie
**sourcée** (layout + scaleType), pas une observation.

## Ce qu'il faut livrer

1. `draw_studios` en `CENTER_CROP` (scaleType 6) sur fond blanc, valeurs
   ci-dessus ; **vérifie** ce que donne le contenu à 960 × 600 et 955 × 522
   (chiffre la boîte du contenu opaque dans les deux cas).
2. **Vérifie aussi l'identité de l'image** : confirme que
   `data_downloader_spash_logo.png` contient bien les logos studios (deux
   marques côte à côte). Si c'est autre chose (image de scène, logo du jeu…),
   dis-le, cherche le bon drawable dans l'APK
   (`unzip -l ~/apks/iav-orig-resign.apk | grep -i logo`) et **ne l'affiche
   qu'avec sa source**.
3. **Ne touche pas** aux phases validées : Gameloft (dégradé + `CENTER_CROP`)
   et chargement (Sid + bande + barre) restent telles quelles. Les minima de
   1 000 ms par phase ne changent pas.
4. Tests déterministes : l'échelle `CENTER_CROP` pour deux tailles d'écran, la
   boîte du contenu, et l'ordre des quatre phases (Gameloft → Studios →
   Chargement → P55).

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais
   plus de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans
   `research/173-chargement-images-5.md` puis `git commit`.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils utiles

```bash
magick /var/tmp/reborn-p55.qVWSpREh/splash/logo.png -crop 568x188+216+220 \
  +repage -format "%[fx:mean.a] %[fx:maxima.a]\n" info:
unzip -l ~/apks/iav-orig-resign.apk | grep -i -E "logo|spash|splash"
unzip -p ~/apks/iav-orig-resign.apk res/layout/gi_layout_logo.xml | strings | head
```

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/ecran_demarrage.rs` ;
- `crates/reborn-app/src/main.rs` (seulement si nécessaire) ;
- un **nouveau** `research/173-chargement-images-5.md` (171 et 172 réservés) ;
- `docs/progress/relais-chargement-images-5.md`.

**Interdits** : les autres fichiers de `crates/reborn-app/src/loading/*.rs`,
`crates/reborn-core/**`, `crates/reborn-render/**`, `crates/reborn-formats/**`,
`crates/reborn-import/src/main.rs` (côté import, demande dans ton relais),
`tools/**`, `Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`,
`AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`.

## Livrables

1. `cargo test --locked -p reborn-app demarrage` pendant le travail.
2. Note `research/173-chargement-images-5.md` + `docs/progress/relais-chargement-images-5.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
