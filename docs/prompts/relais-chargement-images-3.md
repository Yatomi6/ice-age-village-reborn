# Consigne · lot `chargement-images-3` — afficher enfin les deux écrans de démarrage

Worktree `agent/chargement-images-3`. Tranche 1 (démarrage) ouverte.

Travaille en français. Lis `AGENTS.md`, `research/161-chargement-images-2.md`,
`research/156-chargement-images.md`, `research/76-demarrage.md`,
`docs/progress/relais-chargement-images-2.md`.

**Aucune vérification visuelle** : pas de capture, pas de comparaison d'images.
Le propriétaire juge l'écran. Les captures de l'original restent hors dépôt ;
on les DÉCRIT en texte.

## Le retour du propriétaire (essai du 30 décembre)

> « ece3cee il n'y a apparemment aucune image de trouvée, ni celle avec le logo
> skydive, ni celle avec la barre de chargement. »

## Diagnostic de l'intégrateur (deux causes, toutes deux à corriger)

1. **Les images ne peuvent pas entrer dans le cache du propriétaire.**
   `reborn-import --splash ~/apks/iav-orig-resign.apk /var/tmp/reborn-p55.qVWSpREh`
   échoue :

   ```
   Import impossible : dossier de cache refusé : /var/tmp/reborn-p55.qVWSpREh
   ```

   cause : `crates/reborn-import/src/main.rs` refuse tout cache contenant
   `.import-v1` (ligne ~798, même garde que l'import complet). Le cache du
   propriétaire est un cache complet : il a donc **zéro** fichier sous
   `splash/loading/`. Vérifié ici : `/var/tmp/reborn-p55.qVWSpREh/splash/`
   ne contient que `logo.png` et `background.json`.
   `--splash` n'écrit pourtant que sous `splash/` : la garde doit rester
   (pas d'écriture dans un dépôt Git, pas de lien symbolique) mais **cesser
   de refuser un cache déjà importé**. Ajoute le test qui le prouve.
   Après correction, exécute l'extraction sur le cache du propriétaire : il
   doit contenir `splash/loading/loading_bg.png` et les fichiers de
   `LOADING_ASSETS`.

2. **Le client ne dessine jamais d'écran de chargement.**
   Dans `crates/reborn-app/src/main.rs` (~lignes 199-215) : le logo s'affiche
   une seule image (`splash_preloaded` passe à vrai, puis `show_loading = true`
   dès la frame suivante) et l'on saute directement dans P55
   (`loading::LoadingScreen::load` rend `Some` immédiatement). Résultat
   observable : un flash d'une image puis P55. Aucun écran « Sid suspendu à la
   stalactite » n'existe dans le code.

## Ce que le propriétaire doit voir (captures de l'original, décrites en texte)

Ces deux écrans sont **observés par le propriétaire dans le jeu original** :
c'est la provenance de l'ordre et de la composition. À écrire tel quel dans
`research/162-chargement-images-3.md` (provenance : essai propriétaire,
30 décembre 2026) — ne pas prétendre que le dump le démontre.

### ÉCRAN 1 — logos des studios

- fond **BLANC pur** (`#FFFFFF`), plein écran ;
- les deux logos côte à côte au centre, occupant ~40–60 % de la hauteur de
  l'écran : « FOX DIGITAL ENTERTAINMENT » en bleu à gauche, « Blue Sky STUDIOS »
  bleu foncé à droite ;
- **aucun texte, aucun bouton**.
- asset : `res/drawable/data_downloader_spash_logo.png` =
  `cache/splash/logo.png` (1000 × 625, RGBA, fond transparent, pixels opaques
  dans la boîte x 216..784 / y 220..408).
- ⚠️ le code actuel peint ce logo **sur le dégradé bleu** de
  `logo_background_color.xml` et en **centerCrop** : ce n'est pas l'écran 1.
  Le dégradé appartient à un autre écran de logo (vérifie le layout APK
  `gi_layout_logo.xml` / son style pour savoir lequel). Ne le supprime pas
  sans trace : dis dans la note ce à quoi il se rattache.

### ÉCRAN 2 — chargement

- image **PLEIN ÉCRAN** : `loading_bg.png` (1136 × 638) — Sid suspendu à une
  stalactite, paysage enneigé, logo « ICE AGE VILLAGE » en haut à droite
  (le mode d'échelle se lit dans `loadingbg.xml` : ne pas deviner, recopier) ;
- en bas, un **bandeau sombre semi-transparent** portant le texte :
  « Play healthy! It is recommended that you take breaks from time to time
  during a long play session. » ;
- juste en dessous, la **barre de progression** : rectangle **BLANC** avec
  remplissage **BLEU partant de la gauche** (≈ moitié à mi-chargement).

Textes et ressources :

- le bandeau correspond à `res/layout/loading.xml` (fond `#551b73aa`, texte
  blanc 18 sp) ou à `data_downloader_background` ; tranche par le layout.
- la chaîne existe dans `resources.arsc` sous les clés
  `data_downloader_slideshow_text_000_XX` (AR, DE, EN, ES, FR, ID, IT, JP, KR,
  PT, RU, SC…). Cherche la **valeur** anglaise dans l'APK et dans les `.LANG`
  du cache. Si la valeur n'est pas livrée dans l'APK : prends le texte
  **verbatim** ci-dessus avec la provenance « essai propriétaire », et
  demande une entrée `UNKNOWNS` (traductions non sourcées) dans ton relais.
- la barre : `loadingbg.xml` (200 dp de large, `max=100`, marge basse 16 dp)
  et `progress_bar_blue.xml` (piste blanche, remplissage `#29acff`, bordure
  `#2395d1` 1 dp, coins 2 dp) — déjà relevés au lot précédent, à réutiliser.

## La progression (question posée explicitement)

`FUN_00492a4c` : `delta = (now - UI+0xcc8) * *(float*)(UI+0x11f18)`, delta
négatif ramené à 0, delta brut dans `UI+0xcc4` **et aussi** `UI+0xcc0`,
delta plafonné à **200** ajouté à `UI+0xcd0`. Son appelant `FUN_00492a08`
(test `*(UI+0x388)+0x2c`) est appelé par `0x0086b524`. `FUN_00495fd0` passe
`*(UI+0xcc4)` à `FUN_00688b60` (pont vers le côté Java).

**Dis dans ta note si la conversion de `UI+0xcd0` (0..200) vers le
`ProgressBar` (max 100) est démontrée ou non.** Pistes non encore explorées :
le pont Java — `classes2.dex` contient `showLoadingScreen`, `slideshow`,
`dataDownloaderService` et les clés `data_downloader_slideshow_text_00x` ;
cherche qui appelle `setProgress` (6 occurrences dans `classes2.dex`).
Si la conversion n'est pas démontrée : **aucune valeur inventée** — la barre
est alimentée par le rapport `min(UI+0xcd0, 200) / 200`, écrit noir sur blanc
comme **hypothèse** (le propriétaire a vu la barre à moitié à mi-chargement),
et listée en `UNKNOWNS`.

## Durées et ordre

- Ordre demandé : **logos studios → chargement → P55**. C'est un constat du
  propriétaire, pas une preuve du dump ; note-le ainsi (U028 reste ouvert).
- Les durées : cherche-les (`FUN_00561ab0` est absent du dump ; `UI+0x11f18`
  est le taux de l'accumulation, cherche où il est écrit). À défaut de durée
  sourcée, **les deux écrans doivent rester visibles à l'œil** : le logo n'est
  pas un flash d'une image, et l'écran de chargement reste le temps que
  l'accumulation `FUN_00492a4c` met à monter (le taux décodé), la barre se
  remplissant à chaque frame. Documente le choix en `UNKNOWNS` (U026) avec la
  valeur retenue et sa provenance.

## Outils

```bash
python3 tools/cases.py --addr 0x492a4c --show --lines 120
python3 tools/cases.py --addr 0x495fd0 --show --lines 120
python3 tools/cases.py --dossier 0xcc0
python3 tools/resumes.py --query chargement
unzip -l ~/apks/iav-orig-resign.apk | grep -i -E "loading|slideshow|spash"
unzip -p ~/apks/iav-orig-resign.apk res/layout/loadingbg.xml | xxd | less
```

Dump : `~/tmp/reborn-exports/all.txt`. Désassemblé :
`llvm-objdump -d --start-address=0x... ~/apks/iav_work/lib/arm64-v8a/libiceage.so`.
Ghidra seulement si le dump ne répond pas : `-noanalysis` obligatoire,
`-readOnly` sur `/home/yatomi/tmp/ghidra_proj_shop`.

## Fichiers que tu peux écrire

- `crates/reborn-import/src/main.rs` (garde `--splash` + test) ;
- `crates/reborn-app/src/main.rs` (ordre des écrans, tirage des deux écrans) ;
- un **nouveau** fichier `crates/reborn-app/src/loading/ecran_demarrage.rs`
  (ou nom voisin préfixé `demarrage_`) ;
- `research/162-chargement-images-3.md` ;
- `docs/progress/relais-chargement-images-3.md`.

**Interdits** (un seul écrivain par fichier) : `crates/reborn-app/src/loading/*.rs`
existants (`intro.rs`, `hud.rs`, `village.rs`, `market.rs`, `walkers.rs`,
`birds.rs`, `level_up.rs`, `quest.rs`, `companion.rs`, `coin_price.rs`,
`market_info.rs`, `p6_clock.rs`), `crates/reborn-app/src/loading.rs`,
`crates/reborn-core/**`, `crates/reborn-render/**`, `crates/reborn-formats/**`,
`tools/**`, `Cargo.toml` / `Cargo.lock` racine, `AGENTS.md`, `PROGRESS.md`,
`UNKNOWNS.md` (liste les entrées à ajouter dans ton relais, je les intègre),
`docs/progress/board.md`, `docs/prompts/**`.

## Méthode et livrables

1. Reproduis : `cargo run --locked -p reborn-import -- --splash ~/apks/iav-orig-resign.apk /var/tmp/reborn-p55.qVWSpREh`
   doit réussir et remplir `splash/loading/`.
2. Corrige l'affichage ; pendant le travail :
   `cargo test --locked -p reborn-app <filtre>` et
   `cargo test --locked -p reborn-import <filtre>`.
3. Tests déterministes : refus d'un cache sous Git conservé, acceptation d'un
   cache déjà importé, présence des ressources `splash/loading`, enchaînement
   des écrans (logos → chargement → P55) et géométrie de la barre calculée sur
   une taille d'écran donnée.
4. Note `research/162-chargement-images-3.md` (sources, conversion 0..100
   démontrée ou non, durées, ce qui reste inconnu) et
   `docs/progress/relais-chargement-images-3.md`.
5. **`./dev check` seulement à la fin** (doit finir par OK).
6. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine ta réponse par : le **SHA complet** (`git rev-parse HEAD`), le
résultat de `./dev check`, `git log --oneline main..HEAD`, les entrées
`UNKNOWNS` à ajouter, et la **commande de lancement recopiée en clair** :

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

avec la liste de ce que le propriétaire doit voir (écran 1 puis écran 2 avec
la barre, puis P55).
