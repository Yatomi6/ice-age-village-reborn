# Consigne · lot `quete-bulle-sid-3` — bulle de quête sur Sid, son dialogue et son texte

Worktree `agent/quete-bulle-sid-3`, créé sur `main` = `84acc3d`. Tranche 1
ouverte. **Trois symptômes d'un même bloc : la bulle de quête sur Sid.**

Travaille en français. Lis `AGENTS.md`, `docs/progress/relais-suite-bulle-sid-2.md`
(54 lignes, lot intégré) et l'en-tête de `crates/reborn-app/src/loading/quest.rs`
(lignes 1–75). Ne relis pas 148 ni 137 en entier.

## Le retour du propriétaire (essai du 30 décembre, après `92822c1`)

> 1. « la **bulle orange de quête** après le niveau 2 est **trop basse** sur Sid » ;
> 2. « il **manque la fenêtre de dialogue de Sid** pour dire de cliquer sur cette
>    quête », et « **Sid ne doit plus bouger** à ce moment-là » ;
> 3. « le **texte de la fenêtre de dialogue** de la quête est mal mis, on ne le
>    lit pas bien (le texte en dessous de *vie de famille*) ».

## Ce qui est établi (à vérifier, pas à croire)

- `quest.rs` : bulle portée par l'acteur (`0071e6bc`, slot `+0x80` de
  `01934c40`), sprite `+0x128` pris dans `24_004` (`006e1844`), animation
  **48** (`0085664c(sprite, 0x30, 0, 0)`), posée au **point projeté de
  l'acteur, échelle 1,0** (`SCALE = 1.`), alpha par `008565f4`.
- Le lot `suite-bulle-sid-2` a reproduit la file : après le niveau 2 et la
  fermeture de P11, `006f611c` → `00499958`, clic sur la bulle → **P24**
  (`006c89b0`, `006f36cc`, `006f4ae8`), titre `006ce050`, deux lignes de
  tâches `006ce6b0`/`006ce860`, libellés `21_004`.
- Le porteur peut repartir (aucun verrou) ; le lot précédent l'a constaté.

## Ce qu'il faut établir, dans cet ordre

### 1. Pourquoi la bulle est trop basse sur Sid

Le point de pose est `project(cell)` de l'acteur. Vérifie, à l'assembleur ou par
le dump, **l'aframe de l'animation 48** (`37` = `anim - 1` du bloc `anims` de
`24_004`) : ses `offsets` sont dans l'en-tête de la planche (`+offset` du
`aframe`). Si l'animation 48 a un offset vertical (comme le `(0, −34)` de
`24_004` anim 2 pour la pastille du lot 163), le client qui ne l'applique pas
pose la bulle **trop bas d'exactement cet offset**. Chiffre-le : adresse de
lecture, valeur, position obtenue / attendue.

Vérifie aussi le **fmodule** de l'icône (décalage `(−29, −30)`-like) et
l'ordre : sprite de bulle puis icône (`quest.rs` l. 19-20).

### 2. La fenêtre de dialogue de Sid (« clique sur cette quête »)

Le lot 148 a établi le clic sur la bulle, pas ce qui **précède**. Cherche le
panneau/écran de dialogue qui, au moment de la bulle, demande de cliquer
dessus :

- dans la file `004e7784` / `0050b734` / la machine d'état du tutoriel
  (`crates/reborn-core/src/tutorial.rs`), quelle étape ouvre un dialogue dont
  le texte existe dans les `.LANG` (cherche une clé dont la valeur anglaise
  parle de cliquer sur la quête — `grep -i "click" lang/*.bin` via le cache du
  propriétaire, hors dépôt) ;
- ces dialogues passent par `intro.rs` (`Dialogue::load`) : dis si c'est le même
  rendu que P55 ou un autre.

**Puis corrige** : la fenêtre doit apparaître au bon moment et **le porteur doit
s'arrêter** pendant ce temps (le lot 148 écrit que « le porteur peut repartir »
— ici, il ne doit plus bouger). Si l'arrêt demande une modification dans
`walkers.rs` (**fichier d'un autre lot**), ne l'écris pas : décris-le en trois
lignes dans ton relais, l'intégrateur l'appliquera.

### 3. Le texte mal placé dans la fenêtre (sous « vie de famille »)

C'est le bloc de texte des tâches (`006ce6b0` / `006ce860`) ou la ligne du titre
`21_004`. Mesure : `x`/`y` attendus par la source (ancre de la fiche, `delta`,
`origin`) contre la position dessinée. Donne la position obtenue / attendue en
pixels et corrige l'ancre ou la ligne.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier ; 40 lignes de la zone
   utile, ou 40 instructions de désassemblage par tranche.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule) :
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans `research/175-quete-bulle-sid-3.md`
   puis `git commit`. Jamais plus de 3 étapes sans commit.
5. À la moitié de ta fenêtre (ou après 15 échanges) : arrête, écris, commite,
   rends le relais avec ce qui est acquis.

## Outils

```bash
python3 tools/cases.py --addr 0x71e6bc --show --lines 60
python3 tools/cases.py --addr 0x71e3bc --show --lines 40
python3 tools/cases.py --addr 0x85664c --show --lines 30
python3 tools/resumes.py --query quête | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
`-noanalysis` obligatoire, `-readOnly` sur `/home/yatomi/tmp/ghidra_proj_shop`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/quest.rs` ;
- `crates/reborn-app/src/loading/intro.rs` (si la fenêtre de dialogue y vit) ;
- un **nouveau** `research/175-quete-bulle-sid-3.md` ;
- `docs/progress/relais-quete-bulle-sid-3.md`.

**Interdits** : le reste de `crates/reborn-app/src/loading/*.rs` (dont
`hud.rs`, `walkers.rs`, `village.rs`) et `loading.rs`, `crates/reborn-core/**`,
`crates/reborn-render/**`, `crates/reborn-formats/**`, `crates/reborn-import/**`,
`tools/**`, `Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`,
`AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`, `main.rs`.

## Livrables

1. `cargo test --locked -p reborn-app quest` et `story` pendant le travail.
2. Note `research/175-quete-bulle-sid-3.md` + `docs/progress/relais-quete-bulle-sid-3.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
