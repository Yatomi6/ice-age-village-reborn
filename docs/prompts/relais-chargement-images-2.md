# Consigne · lot `chargement-images-2` — afficher les images de chargement (suite)

Worktree `agent/chargement-images-2`. Tranche 1 ouverte.

Travaille en français. Lis `AGENTS.md` (règles absolues),
`research/156-chargement-images.md` et `docs/progress/relais-chargement-images.md`
(le lot précédent : il a documenté sans rien coder), `research/76-demarrage.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « Effectivement je ne vois pas de changement, ce qui est décevant. »

Le lot précédent s'est arrêté sur une limite : **le cache n'avait pas les
images** et **`crates/reborn-app/src/main.rs` n'était pas dans sa liste
d'écriture**. Ces deux verrous sont levés ci-dessous.

## Les images sont dans l'APK (vérifié)

`unzip -l ~/apks/iav-orig-resign.apk` :

| ressource | taille |
|---|---|
| `res/drawable/loading_bg.png` | 1 047 601 o, 1136 × 638 |
| `res/drawable/data_downloader_slideshow_image_1..4.png` | 800 × 480 (la 4 = Sid sautant vers un gland) |
| `res/drawable/friend_loading_bg.png` | 108 492 o |
| `res/layout/loadingbg.xml` | la barre : 200 dp, max 100, marge basse 16 dp, fond blanc, remplissage bleu `progress_bar_blue` |

`reborn-import/src/main.rs` contient déjà `extract_splash(apk, cache)` (dans
`fn extract_splash`) qui écrit `cache/splash/` (`logo.png`, `background.json`) :
**étends-la** pour extraire aussi ces images et la mise en page de `loadingbg.xml`.

## Ce qu'il faut livrer

1. **l'extraction** : `reborn-import` copie `loading_bg.png`, les
   `data_downloader_slideshow_image_*.png` et, si utile, `friend_loading_bg.png`
   dans le cache (`~/iav-cache/splash/` ou un sous-dossier `loading/`). Cache
   absent = rien de planté, message clair.
2. **l'affichage** : l'écran de chargement du lancement, entre le logo et P55,
   avec l'image de fond, la **barre de progression** (géométrie et remplissage
   depuis `loadingbg.xml` / le `progress_bar_blue`), et l'**astuce**
   (`MessageLoadingScreenHint1..23`, sélection déjà décodée, U024).
3. **le moment** où la barre progresse (`FUN_00492a4c` : delta plafonné à 200
   accumulé dans `UI+0xcd0`) — dis si la conversion vers 0..100 est démontrée ;
   sinon, barre à une valeur sourcée et `UNKNOWNS` pour le reste.
4. **l'image « skydive »** : `data_downloader_slideshow_image_4.png` est la
   candidate (Sid sautant) ; vérifie par le code de `005e0850` / de l'écran
   natif de quel écran elle vient réellement (slideshow téléchargement ?) —
   ne l'affiche que si la source le justifie.
5. Décris dans ton relais **l'ordre exact des écrans** (logo → chargement →
   P55) et la geométrie de la barre, pour que le propriétaire compare sans
   capture.

⚠️ Ne peins rien sans source. Une image dont l'écran d'accueil n'est pas prouvé
est documentée mais pas affichée.

## Outils

```bash
python3 tools/cases.py --addr 0x492a4c --show
python3 tools/cases.py --addr 0x4a5568 --show --lines 120
python3 tools/resumes.py --query chargement
unzip -l ~/apks/iav-orig-resign.apk | grep -i -E "loading|slideshow"
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
`-noanalysis` obligatoire, `-readOnly` sur `/home/yatomi/tmp/ghidra_proj_shop`.

## Fichiers que tu peux écrire

`crates/reborn-import/src/main.rs`,
`crates/reborn-app/src/main.rs`,          ← **autorisé pour ce lot**
`crates/reborn-app/src/loading/intro.rs`,
`crates/reborn-app/src/loading/hud.rs`,
un nouveau fichier sous `crates/reborn-app/src/loading/` (préfixe `splash`),
`research/161-chargement-images-2.md`,
`docs/progress/relais-chargement-images-2.md`.

**Interdits** : `loading/village.rs`, `walkers.rs`, `birds.rs`, `market.rs`,
`coin_price.rs`, `companion.rs`, `level_up.rs`, `quest.rs`,
`crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`, `Cargo.toml`/`Cargo.lock` racine.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
depuis le lancement (le cache doit contenir les images : rejoue
`reborn-import` si besoin).
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + tests déterministes (extraction si cache absent → message, ordre des
écrans, géométrie de la barre), note `research/161-chargement-images-2.md`,
fichier de progression. Commits par responsabilité. **Ne pousse pas, ne fusionne
pas** : termine par le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD` et la **commande de lancement du
jeu** recopiée en clair, avec ce que le propriétaire doit voir.
