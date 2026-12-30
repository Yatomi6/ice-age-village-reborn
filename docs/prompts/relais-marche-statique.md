# Consigne · lot `marche-statique` — les PNJ ne marchent pas après le premier dialogue

Worktree `agent/marche-statique`, créé sur `main` = `7e30de6`. Tranche 1
ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md`, `docs/progress/relais-marche-depart.md`
(61 lignes, lot **intégré**) et `docs/progress/relais-v1-manny.md` (50 lignes).

## Le retour du propriétaire (essai du 30 décembre, après `e13b371`)

> « Les PNJ ne marchent pas juste après le **premier dialogue** : ils sont
> **statiques** alors qu'ils devraient être **mobiles**. Avant l'intégration du
> commit qui replaçait Manny, ça marchait je crois. »

**Le lot précédent a mal compris la demande** : il a traité « ils mettent du
temps à se mettre à marcher » (horloge d'arrêt, ouverture des quêtes au
chargement). Le problème réel est **binaire** : après le premier dialogue de
P55, les deux acteurs ne bougent **pas du tout**. Et c'est peut-être une
**régression** du lot `v1-manny` (commit `8651694`, grille `7 × 14`).

## Ce qu'il faut établir, dans cet ordre

### 1. Bisecter la régression (le plus rapide)

```bash
git log --oneline -- crates/reborn-app/src/loading/walkers.rs | head -20
git show 8651694 -- crates/reborn-app/src/loading/walkers.rs | head -80
```

`8651694` (« Rouvrir les parcelles 7 × 14 dans la grille des marcheurs ») a
ajouté la passe `004c743c` : `grid.release(rect 7 × 14, 0x400)` sur chaque
parcelle de `map.plots`. Reproduis le comportement **avant / après** dans un
test déterministe : acteur à l'origine, `update`, y a-t-il une direction
choisie ? Si l'ancien code bougeait et le nouveau non, tu as la cause.

### 2. Pourquoi aucun pas n'est choisi

`walkers.rs` : `passable(cell) = (cell & 1 != 0 || cell & 0x800 != 0 || cell == 2)
&& cell & 0x400 == 0`. Le choix de direction (`0071bbb4`) exige **deux cases
libres** dans l'axe testé. Vérifie, chiffres en main :

- que les cases voisines de `(4,13)` (Manny) et `(10,7)` (Sid) sont bien
  franchissables après la passe `7 × 14` (`y = 13` est le **bord bas** de la
  grille : `y + 1 = 14` est hors grille — que rend `passable` pour une case hors
  grille ? Le binaire, lui, a l'air de rendre « fermé ») ;
- que l'acteur sort bien de l'état « arrêt » : `+0x320` (`IDLE_MS = 0xfa1`),
  `+0x2b8` (direction), `+0x330` (durée de trajet) ;
- que la boucle de mise à jour est appelée chaque frame par la scène
  (`village.rs` → `Herd::update`), et non seulement au chargement.

### 3. Le lien avec le premier dialogue

Le lot `marche-depart` a ajouté `Habitat::open_quests` en fin de
`Habitat::load` (`hud.rs`) pour activer le porteur plus tôt. Vérifie que
`+0x310`/le drapeau d'offre est bien posé **au chargement** et non après P55 —
et que cela n'a pas déplacé le blocage plus tôt.

## Ce qu'il faut livrer

Le correctif + un test déterministe qui **échoue aujourd'hui** : acteur à
l'origine au chargement, `update(now)` à `now = 0`, puis à `now = 4 002 ms`
(premier pas attendu) → une direction non nulle et une position changée. Si la
cause est dans `village_cells`/la grille, prouve-le par le test avant/après.

⚠️ Ne casse pas : les origines `(4,13)`/`(10,7)`, la pose d'habitat, la bulle
de quête, les acteurs visibles.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans `research/181-marche-statique.md`
   puis `git commit`. Jamais plus de 3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/walkers.rs` ;
- `crates/reborn-app/src/loading/village.rs` (seulement si la boucle de mise à
  jour y est en cause : signale-le dans le relais) ;
- un **nouveau** `research/181-marche-statique.md` ;
- `docs/progress/relais-marche-statique.md`.

**Interdits** : `crates/reborn-app/src/loading/hud.rs`, `quest.rs`, `intro.rs`,
`level_up.rs`, `market.rs`, `companion.rs`, `birds.rs`, `ecran_demarrage.rs`,
`loading.rs`, `main.rs`, tout `crates/reborn-core/**` (décris le besoin en trois
lignes dans ton relais), `crates/reborn-render/**`, `crates/reborn-formats/**`,
`crates/reborn-import/**`, `tools/**`, `Cargo.toml` / `Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `docs/prompts/**`.

## Livrables

1. `cargo test --locked -p reborn-app walkers` pendant le travail.
2. Note `research/181-marche-statique.md` + `docs/progress/relais-marche-statique.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
