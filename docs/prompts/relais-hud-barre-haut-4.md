# Consigne · lot `hud-barre-haut-4` — le HUD dès le niveau 1, et bien agencé

Worktree `agent/hud-barre-haut-4`, créé sur `main` = `14e6a6d`. Tranche 1
ouverte. **Un seul point : la barre supérieure du HUD.**

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-hud-barre-haut-3.md` (114 lignes, lot **intégré**) et
`research/192-hud-barre-haut-3.md` (133 lignes).

## Le retour du propriétaire (essai du 30 décembre, après `9cfcff8`)

> 1. « **Au niveau 1, l'HUD doit être visible aussi.** »
> 2. « Et **l'HUD est mal agencé**. »

## Ce que le lot précédent a établi

- `FUN_0055e500` ne peint une fiche que si son drapeau propre est non nul
  (`word[10]` type 1, `word[7]` types 2 et 7, type 4 toujours) : **ni `0x954`,
  ni `0xa33`, ni `0x8e0` n'entrent dans la boucle de peinture**.
- `FUN_004b4ba0` ne liste pas des éléments : il vide `UI+0x8e0` et annule des
  **travaux asynchrones** (IceAgePlayerVO, QuestStatuses, Resource, Map,
  Inventory, Promos, MarketPrices…), sous le prédicat `FUN_004b4e48`.
- Les fiches visible de la barre (19_000, groupe 103) : **5** (`24_004` 3),
  **6** (45), **7** (269, plaque gauche), **11** (45), **12** (1, étoile de
  niveau), **13** (57), **15** (356), **67** (159, plaque VIP), **93** (464,
  fond d'avatar), **94** (`42_003` 0, image d'avatar).
- **Montants** : boîtes type 7 des fiches **59** (558, 18, 122×20) et **60**
  (745, 18, 110×20), centres (619, 28) et (800, 28) ; valeurs `00808580(0)` /
  `00808580(1)` (profil neuf 5000 / 20), format `FUN_00730534` =
  `coin_price::amount`, police `0x51b` = `1_001`, alignement 3.
- Le client n'affiche la barre qu'à partir du **niveau 2** (`bar_visible`).

## Ce qu'il faut faire

1. **Rendre la barre visible au niveau 1** : le prédicat `bar_visible(niveau ≥ 2)`
   vient d'une lecture de `FUN_004b4e48` que le lot précédent a **réfutée**
   (c'est le masque des travaux asynchrones, pas la barre). Retire la condition
   de niveau — ou remplace-la par la condition réellement sourcée (drapeaux du
   blob, `word[7]`/`word[10]`). Test déterministe : niveau 1 → barre peinte.
2. **Corrige l'agencement** : mesure sur une capture de l'original.
   Les captures du propriétaire sont hors dépôt :
   - `~/Pictures/Screenshots/` (les sept du 30 décembre) ;
   - `screenshots/` à la racine du dépôt (`screenshot-2026-12-26_…`) — la
     capture de **profil niveau 2** montre le HUD complet (U029).
   Repère celle où la barre est visible, mesure la position de **chaque**
   élément (plaque, étoile de niveau, montants, bouton +, VIP, avatar) en px
   du canevas, et compare à ce que le client pose aujourd'hui
   (`bar_position`, `anchor` des fiches, `bar_amount_center`). Corrige les
   ancres/deltas qui ne collent pas, avec les valeurs mesurées (± n px) dans la
   note.
3. Si un élément de la capture n'a pas de source (fiche inconnue), dis-le en
   `UNKNOWNS` — n'invente ni position ni texte.

⚠️ Ne casse pas : le panneau 0xb au-dessus de P0, le dialogue de Sid, la barre
qui reste peinte sous les panneaux, la marche, la caméra.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans
   `research/203-hud-barre-haut-4.md` puis `git commit`. Jamais plus de
   3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x4b4e48 --show --lines 40
python3 tools/cases.py --addr 0x55e500 --show --lines 60
grep -n "bar_visible\|BAR_ROWS\|bar_position" crates/reborn-app/src/loading/hud.rs | head
magick identify screenshots/screenshot-2026-12-26_22-03-58-1-default.png
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/hud.rs` ;
- un **nouveau** `research/203-hud-barre-haut-4.md` ;
- `docs/progress/relais-hud-barre-haut-4.md`.

**Interdits** : `village.rs`, `quest.rs`, `intro.rs`, `walkers.rs`,
`level_up.rs`, `market.rs`, `companion.rs`, `birds.rs`, `ecran_demarrage.rs`,
`loading.rs`, `main.rs`, `crates/reborn-core/**`, `crates/reborn-render/**`,
`crates/reborn-formats/**`, `crates/reborn-import/**`, `tools/**`,
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`.

## Livrables

1. `cargo test --locked -p reborn-app hud` pendant le travail.
2. Note `research/203-hud-barre-haut-4.md` + `docs/progress/relais-hud-barre-haut-4.md`
   (tableau de mesure des positions en tête).
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
