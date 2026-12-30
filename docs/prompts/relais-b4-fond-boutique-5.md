# Consigne · lot `b4-fond-boutique-5` — la mesure est faite, il reste à peindre le décor

Worktree `agent/b4-fond-boutique-5`, créé sur `main` = `5605aea`. Tranche 1
ouverte. **Un seul écart : B4.**

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-b4-fond-boutique-mesure.md` (32 lignes, lot **intégré**)
et `research/198-b4-fond-boutique-mesure.md` (10 lignes).

## Le retour du propriétaire (essai du 30 décembre, après `7b18d38`)

> « Je n'ai vu aucune différence. »

Exact : le lot précédent n'a **rien peint** — il a mesuré la capture et rendu
sa copie. Voici ce qu'il a établi, et qui ouvre la suite.

## Ce que la mesure dit (capture `/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_17-29-27-waydroid.png`, hors dépôt)

- Viewport actif **1863 × 1048** px ; `REFERENCE_HEIGHT = 640` → facteur
  **1,6375** → largeur logique **≈ 1138** (et non 960).
- Le cadre P19 (924 × 555 à (14, 57)) se projette à ≈1513 × 909 px autour de
  (193, 93) : **cohérent**, à ±15 px. L'origine d'eau `y = 327` → 535,5 px,
  cohérente avec la transition mesurée (y ≈ 520–540).
- **Marges latérales d'eau** : ≈168 px à gauche, ≈181 px à droite, de
  `y ≈ 535` à `y ≈ 950`.
- **Le ciel n'est pas uniforme** : à `x = 50`, RGB (42,163,229) en `y = 0` →
  (103,204,237) en `y = 250`. Le client efface avec `SKY` = (41,173,255)
  uniforme.
- Un **nuage** est visible (`x = 1800`, `y = 400`), et une **bordure
  neige/rochers** apparaît vers `y ≈ 990` — le bas n'est pas de l'eau.
- Le chemin `Stage::Market` du client (`crates/reborn-app/src/loading/village.rs`,
  ~l. 1531–1603) **efface avec `SKY`, peint `/58` 006 et saute les boucles
  `ground_frames` et `plot_layers`**.

## Ce qu'il faut faire

1. **Établir les passes du décor périphérique** en boutique : ce que peignent
   `00494228 → 004cff30 → 004d0208 → 00497640` (et l'autre appelant
   `0051ad10`) **autour** de P19 — ciel dégradé, nuage, bord neige/rochers.
   Cherche si ce sont les `ground_frames` / `plot_layers` que `Stage::Market`
   saute, ou une passe dédiée ; cite l'adresse et l'asset.
2. **Peins ce décor** dans `Stage::Market` : au minimum ce que la source
   établit (probablement les couches de sol / berges autour du panneau), avec
   les valeurs mesurées (± n px) pour ce qui n'est pas une constante de table.
3. Vérifie la **cohérence du cadrage** (facteur 1,6375, largeur 1138) : le
   client calcule `width = size[0] × REFERENCE_HEIGHT / size[1]` — confirme que
   c'est bien la même chose que la mesure.
4. Ce qui n'est pas sourçable : `UNKNOWNS` chiffré. **Aucun calque inventé.**

⚠️ Ne casse pas : P19 et ses cartes, la croix, les soldes, l'eau animée
(anim 2, 33 ms), la barre du HUD, le village hors boutique.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans
   `research/205-b4-fond-boutique-5.md` puis `git commit`. Jamais plus de
   3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x494228 --show --lines 60
python3 tools/cases.py --addr 0x51ad10 --show --lines 60
python3 tools/cases.py --addr 0x4cff30 --show --lines 40
sed -n '1520,1610p' crates/reborn-app/src/loading/village.rs
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/village.rs` ;
- un **nouveau** `research/205-b4-fond-boutique-5.md` ;
- `docs/progress/relais-b4-fond-boutique-5.md`.

**Interdits** : `hud.rs`, `quest.rs`, `intro.rs`, `walkers.rs`, `level_up.rs`,
`market.rs`, `companion.rs`, `birds.rs`, `ecran_demarrage.rs`, `loading.rs`,
`main.rs`, `crates/reborn-core/**`, `crates/reborn-render/**`,
`crates/reborn-formats/**`, `crates/reborn-import/**`, `tools/**`,
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`.

## Livrables

1. `cargo test --locked -p reborn-app loading::village` pendant le travail.
2. Note `research/205-b4-fond-boutique-5.md` + `docs/progress/relais-b4-fond-boutique-5.md`
   (obtenu / attendu en px).
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
