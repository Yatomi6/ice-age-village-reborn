# Consigne · lot `b4-fond-boutique-mesure` — B4 : le fond de la boutique, mesuré sur la capture

Worktree `agent/b4-fond-boutique-mesure`, créé sur `main` = `ef7fbcc`. Tranche 1
ouverte. **Un seul écart : B4.**

Travaille en français. Lis `AGENTS.md`, `docs/evidence/B4-fond-boutique.md`
(20 lignes) et `research/165-b4-eau-animee-3.md` (35 lignes : l'état exact du
code).

## La source : la capture de l'original fournie par le propriétaire

> `/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_17-29-27-waydroid.png`

**Hors dépôt** (Pictures), 1914 × 1048 — c'est l'écran de la **boutique
ouverte** dans le jeu original. À citer par ce chemin dans ta note, jamais à
copier dans Git.

Repérage fait ici, à confirmer par toi : en haut et sur les côtés, du **bleu**
(créneau `#2E92C3` / `#61BDEA` / `#93CAE6` sur la grille 16 × 10) ; au centre,
le **panneau crème** (≈ `#E5DEDD`–`#F1E3D1`) ; au milieu de la 5ᵉ bande, du
**vert** (`#A7C36B`, `#ADC778` — les cartes) ; en bas, des gris bleutés.

⚠️ 1914 × 1048 n'est pas le canevas 960 × 600 : la capture contient le cadre
Waydroid. **Établis d'abord la boîte du viewport du jeu** dans la capture, puis
exprime toutes les mesures par rapport à elle.

## Le litige (quatre lots n'ont rien peint)

- `SHOP_BACKDROP_SPRITE = 606` (`006e17c8("/58", 6)`), anim **2**, frames
  **32 → 47**, 33 ms par unité, boucle de 1 584 ms — **sourcé et livré**.
- `SHOP_BACKDROP_METRIC = 2.` : `+0x254` de `/58` entrée 6 = 2,0 (`006e21f8` +
  `00795324`), **confirmé** (recherche 169).
- `SHOP_CENTER = [-159, -370]`, P19 = `36_002` frame 0, **924 × 555 à (14, 57)**
  sur 960 × 600, ciel `clear_background(SKY)` = RVB (41, 173, 255).
- **Conséquence actuelle** : l'eau n'est visible que dans **14 px** de marge
  gauche/droite et la bande du bas.

## Ce qu'il faut faire

1. **Mesurer la capture**, ramenée au canevas 960 × 600 (précision ± n px) :

   | Grandeur | Notre modèle | Mesuré |
   |---|---|---|
   | boîte du panneau P19 | `924 × 555` à `(14, 57)` | ? |
   | part de l'écran couverte | 96 % × 92,5 % | ? |
   | **où l'eau est visible** (marges ? bande du bas ? autour ?) | 14 px + bas | ? |
   | **bande de ciel** : existe-t-elle, quelle hauteur, quelle teinte | (41, 173, 255) | ? |
   | **période du motif d'eau** en px | 235,2 (pas du pavage) | ? |
   | position du panneau par rapport au bord haut | 57 | ? |

2. **Corrige ce que la mesure contredit** : la capture est une mesure de
   l'original, elle **prime sur la lecture du code**. Chaque valeur retenue
   porte sa provenance « mesure, ± n px » et un test déterministe.
3. Si la mesure confirme notre modèle : dis-le **et cherche alors où est
   l'écart** (ce que voit le propriétaire n'est pas ce que peint le code) —
   ordre de dessin, clip, taille de fenêtre, échelle.
4. N'invente aucune valeur : ce qui n'est pas mesurable va en `UNKNOWNS`.

⚠️ Ne casse pas : P19 et ses cartes, la croix de fermeture (lot `b7-croix`),
les soldes, la barre du HUD, le village hors boutique.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans
   `research/198-b4-fond-boutique-mesure.md` puis `git commit`. Jamais plus de
   3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
magick identify /home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_17-29-27-waydroid.png
magick /home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_17-29-27-waydroid.png \
  -resize 64x32\! txt:- | head -40
python3 tools/cases.py --addr 0x52adb0 --show --lines 40
python3 tools/resumes.py --query boutique | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/village.rs` ;
- un **nouveau** `research/198-b4-fond-boutique-mesure.md` ;
- `docs/progress/relais-b4-fond-boutique-mesure.md`.

**Interdits** : `hud.rs`, `quest.rs`, `intro.rs`, `walkers.rs`, `level_up.rs`,
`market.rs`, `companion.rs`, `birds.rs`, `ecran_demarrage.rs`, `loading.rs`,
`main.rs`, `crates/reborn-core/**`, `crates/reborn-render/**`,
`crates/reborn-formats/**`, `crates/reborn-import/**`, `tools/**`,
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`.

⚠️ `village.rs` est partagé avec plusieurs lots (marche, caméra, océan) :
modification **localisée**, commits par responsabilité, zones touchées citées
dans le relais.

## Livrables

1. `cargo test --locked -p reborn-app loading::village` pendant le travail.
2. Note `research/198-b4-fond-boutique-mesure.md` + `docs/progress/relais-b4-fond-boutique-mesure.md`
   (le tableau de mesure en tête).
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
