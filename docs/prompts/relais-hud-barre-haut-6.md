# Consigne · lot `hud-barre-haut-6` — mesurer la barre du HUD sur la référence du propriétaire

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-hud-barre-haut-5.md` (36 lignes) et
`research/207-hud-barre-haut-5.md` (17 lignes).

## Le retour du propriétaire (essai du 30 décembre, après `2bab2b2`)

> « Rien n'a changé au niveau visuel de l'HUD. Voici la référence prise au
> niveau 2 : `/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_22-48-26-waydroid.png` »

**Cette capture est la source.** Hors dépôt, **1455 × 110** — c'est une découpe
de la **barre supérieure** de l'original (village, niveau 2). À citer par ce
chemin dans ta note, jamais à copier dans Git.

## Ce que le lot précédent a établi (et sa propre limite)

- Le drapeau d'ancre est `word[28]` (type 1) / `word[12]` (type 7) ; les dix
  fiches de `BAR_ROWS` et les 59/60 l'ont **à 0** → en résolution standard
  **`dx = 0`**, le `x` de table est la position. `bar_position` a été corrigée
  en conséquence (la racine 7 est supprimée).
- Sa limite assumée : « l'écart d'agencement vu par le propriétaire vient donc
  d'ailleurs — **taille des frames** `24_004`/`42_003`, **ordre de peinture**,
  ou **décalage vertical `param_5`** de `005536bc` non décodé » (U050).

## Ce qu'il faut faire

1. **Mesure la référence** (1455 × 110) : pour chaque élément de la barre
   (plaque `24_004` 269, étoile de niveau `24_004` 1, montants 59/60, boutons +
   `24_004` 45, plaque VIP `24_004` 159, avatar `24_004` 464 / `42_003` 0), donne
   sa **boîte en px** dans la découpe. Astuce :
   `magick capture.png -colorspace gray -scale 1455x1\! txt:-` puis profil par
   colonnes pour trouver les ruptures ; même chose en lignes.
2. **Rapporte-la au canevas** : la découpe est prise à la résolution de l'écran
   du propriétaire (viewport 1863 × 1048, facteur 1,6375 pour 640 →
   largeur logique ≈ 1138). Donne la position et la taille **logiques** de
   chaque élément.
3. **Compare au client** : capture ton client (`xvfb-run -a -s "-screen 0 1280x720x24"`
   puis `magick import -window root`, hors dépôt) et mesure les mêmes boîtes.
   Écarte les éléments dont la position diffère, en px, dans un tableau.
4. **Corrige la cause** : lis la fin de `005536bc` (`--lines 90`) pour le
   **décalage vertical `param_5`** (U050), et vérifie les **tailles de frames**
   employées (`24_004` 269, 45, 1, 57, 356, 159, 464) contre la mesure. Corrige
   dans `hud.rs`, avec un test déterministe par élément corrigé.
5. Ce qui reste non établi : `UNKNOWNS` chiffré. **Aucune position inventée.**

⚠️ Ne casse pas : la barre visible au niveau 1, le panneau 0xb par-dessus P0, le
dialogue de Sid, la marche, la caméra.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/211-hud-barre-haut-6.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
magick identify /home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_22-48-26-waydroid.png
magick /home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_22-48-26-waydroid.png \
  -format "%[pixel:p{100,55}] %[pixel:p{700,55}]\n" info:
python3 tools/cases.py --addr 0x5536bc --show --lines 90
```

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`, `research/211-hud-barre-haut-6.md`,
`docs/progress/relais-hud-barre-haut-6.md`.

**Interdits** : tout le reste (`village.rs`, `quest.rs`, `intro.rs`,
`walkers.rs`, `level_up.rs`, `market.rs`, `companion.rs`, `birds.rs`,
`ecran_demarrage.rs`, `loading.rs`, `main.rs`, `crates/reborn-core/**`,
`crates/reborn-render/**`, `crates/reborn-formats/**`, `crates/reborn-import/**`,
`tools/**`, `Cargo.toml`/`Cargo.lock`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `docs/prompts/**`).

## Livrables

`cargo test --locked -p reborn-app hud` pendant le travail ; **`./dev check`**
une seule fois à la fin ; commits par responsabilité ; **ne pousse pas, ne
fusionne pas**. Termine par : SHA complet (`git rev-parse HEAD`), résultat de
`./dev check`, `git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de
lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
