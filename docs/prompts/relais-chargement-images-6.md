# Consigne · lot `chargement-images-6` — l'écran studios depuis la capture du propriétaire

Worktree `agent/chargement-images-6`, créé sur `main` = `9238c52`. Tranche 1
ouverte. **Un seul point : l'écran studios (Fox / Blue Sky).**

Travaille en français. Lis `AGENTS.md`, `docs/progress/relais-chargement-images-5.md`
(49 lignes, lot intégré) et rien d'autre au départ.

## Le constat du lot précédent

Le lot 5 a établi que **l'image de l'écran studios n'est pas livrée dans
l'APK** (ni dans les 275 textures extraites, ni dans les `blobs/`) et a retiré
`draw_studios` : aujourd'hui le client n'affiche qu'un **écran blanc** pendant
la phase `Studios` (1 000 ms).

## La source que le propriétaire vient de fournir

> « `/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_18-04-54-waydroid.png`
> — c'est cette image qu'il faut. »

Capture de l'original sous Waydroid, **hors dépôt** (Pictures), 1914 × 1048.
Relevé fait ici par l'intégrateur, à confirmer par toi :

| Grandeur | Mesure |
|---|---|
| fond | **blanc** |
| contenu (logos) | **1361 × 216 px** à **(269, 425)** dans la capture (trim à 8 % après retrait du cadre : `magick … -crop 1860x1000+27+24 +repage -fuzz 8% -trim`) |
| centrage | horizontalement centré (269 + 680 = 949 ≈ 957) ; hauteur : milieu à 533 ≈ 524 |
| couleurs du contenu | moyenne (0,68 ; 0,79 ; 0,87) → logos bleus/rosés sur blanc |

⚠️ 1914 × 1048 n'est pas le canevas 960 × 600 : la capture contient le cadre
de la fenêtre Waydroid. **Établis d'abord la boîte du viewport du jeu** dans la
capture (la zone blanche utile), puis exprime les ratios par rapport à elle
(largeur du bloc / largeur du viewport, hauteur / hauteur), pas par rapport à
l'image entière.

## Ce qu'il faut faire

1. **Extraire l'image dans le cache local** (hors dépôt) :
   `/var/tmp/reborn-p55.qVWSpREh/splash/studios.png` — découpe la boîte du bloc
   logos à sa résolution native, sans rééchantillonnage. Donne la commande
   exacte dans la note (elle doit être rejouable par le propriétaire). Ajoute
   un garde-fou : si la capture est absente, ne rien écrire.
2. **Le client** (`crates/reborn-app/src/loading/ecran_demarrage.rs`) :
   `EcranDemarrage::load` lit `splash/studios.png` **si présent** et
   `draw_studios` le pose **centré sur blanc**, à l'échelle mesurée à l'étape
   précédente (largeur du bloc = *r* % de la largeur de l'écran, hauteur
   cohérente avec le ratio de l'image). Si le fichier est absent : l'écran
   blanc actuel, avec une ligne de journal. Rien d'autre ne change (phases,
   durées, Gameloft, chargement).
3. **Provenance** : cette image est une **capture propriétaire hors dépôt**,
   pas un asset de l'APK. Écris-le tel quel dans la note et dans un
   commentaire du code ; aucun octet de la capture ne doit entrer dans Git.
4. **Tests déterministes** : échelle du bloc pour deux tailles d'écran
   (960 × 600 et 955 × 522) à partir des ratios mesurés, ordre des phases
   inchangé, absence de fichier → écran blanc.

⚠️ Ne remets pas `splash/logo.png` (`data_downloader_spash_logo.png`) dans cet
écran : le lot 5 a montré que ce n'est pas l'image studios.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans `research/179-chargement-images-6.md`
   puis `git commit`. Jamais plus de 3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
magick /home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_18-04-54-waydroid.png \
  -crop 1860x1000+27+24 +repage -fuzz 8% -trim -format "%wx%h+%X+%Y\n" info:
magick identify -verbose /home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_18-04-54-waydroid.png | head -20
```

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/ecran_demarrage.rs` ;
- `crates/reborn-app/src/main.rs` (seulement si nécessaire) ;
- un **nouveau** `research/179-chargement-images-6.md` ;
- `docs/progress/relais-chargement-images-6.md`.

**Interdits** : les autres fichiers de `crates/reborn-app/src/loading/*.rs`,
`crates/reborn-core/**`, `crates/reborn-render/**`, `crates/reborn-formats/**`,
`crates/reborn-import/src/main.rs` (demande dans ton relais),
`tools/**`, `Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`,
`AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`.

## Livrables

1. `cargo test --locked -p reborn-app demarrage` pendant le travail.
2. Note `research/179-chargement-images-6.md` + `docs/progress/relais-chargement-images-6.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
