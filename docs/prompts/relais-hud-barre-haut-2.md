# Consigne · lot `hud-barre-haut-2` — la barre du haut n'apparaît toujours pas

Worktree `agent/hud-barre-haut-2`, créé sur `main` = `42b9862`. Tranche 1
ouverte. **Un seul point : V5, la barre supérieure.**

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-hud-barre-haut.md` (58 lignes, lot **intégré**) et
`research/183-hud-barre-haut.md` (73 lignes).

## Le retour du propriétaire (essai du 30 décembre, après `5c2d4e6`)

> « **Aucun HUD n'est visible toujours, il n'y a eu aucun changement.** »

Le lot précédent a peint la barre (19_000 fiches 0, 1, 3) derrière
`bar_visible(self.game.borrow().level)` (`level >= 2`). Elle n'apparaît pas.

## Le suspect n° 1, déjà localisé

`crates/reborn-app/src/loading/hud.rs`, `draw` (~l. 612) :

```rust
if !draws_p0_layer(family.stage, self.level_up_open()) {
    return;
}
```

et `draws_p0_layer` (l. 75) :

```rust
fn draws_p0_layer(stage: Stage, level_up: bool) -> bool {
    stage == Stage::Animal || level_up
}
```

**La barre est peinte à l'intérieur de la couche P0** (l. 635). Or la couche
P0 n'est dessinée que pendant `Stage::Animal` ou quand le panneau 0xb est
ouvert. Au niveau 2 (stage `Exhausted` ou après), **le dessin sort avant la
barre** : la barre est peinte mais jamais atteinte.

À vérifier aussi, dans l'ordre :

1. **La porte `draws_p0_layer`** : d'où vient-elle ? Quelle source dit que P0
   n'est peinte que dans ces deux cas ? Un commentaire du fichier dit que « en
   fin de file (`Stage::Exhausted`), la couche P0 reste peinte sous 0xb » —
   contradiction possible. Tranche avec le binaire (`0055e500`, `005f68d0`,
   `FUN_004b4e48` de la recherche 183 : le prédicat qui retire les éléments du
   HUD est `niveau affiché − 1 < 1`, donc présent au niveau 2 — il ne parle pas
   de l'étape du tutoriel).
2. **`UI+0xa33 == 0`** (second terme de `FUN_004b4e48`, non modélisé par le lot
   précédent) : s'il est faux après le niveau 2, c'est lui qui retire la barre.
   Établis qui écrit `a33` (`FUN_0048c6b4` pose 1, `FUN_00499b44` remet 0 sous
   condition `(param_2 & 1) != 0`) et quand.
3. **Le niveau réellement atteint** : `self.game.borrow().level` vaut-il 2 au
   moment où tu regardes ? Ajoute un journal temporaire si besoin, puis retire-le.
4. **L'ordre de dessin** : la barre est peinte avant `self.labels.font()`, donc
   avant le reste de P0 — vérifie qu'aucun élément ne la recouvre.

Puis corrige la porte fautive (ou l'ordre), avec un test déterministe :
au niveau 2, `draw` atteint la barre — teste la fonction de porte, pas un
rendu.

⚠️ Ne casse pas ce qui a été validé : P0 reste peinte **sous** le panneau 0xb,
le panneau 0xb et le dialogue de quête fonctionnent, la barre n'apparaît pas
au niveau 1.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans
   `research/188-hud-barre-haut-2.md` puis `git commit`. Jamais plus de
   3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x4b4e48 --show --lines 60
python3 tools/cases.py --addr 0x4b4ba0 --show --lines 60
python3 tools/cases.py --addr 0x499b44 --show --lines 40
python3 tools/resumes.py --query HUD | head -20
grep -n "draws_p0_layer" crates/reborn-app/src/loading/hud.rs
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/hud.rs` ;
- un **nouveau** `research/188-hud-barre-haut-2.md` ;
- `docs/progress/relais-hud-barre-haut-2.md`.

**Interdits** : `village.rs`, `quest.rs`, `intro.rs`, `walkers.rs`,
`level_up.rs`, `market.rs`, `companion.rs`, `birds.rs`, `ecran_demarrage.rs`,
`loading.rs`, `main.rs`, `crates/reborn-core/**`, `crates/reborn-render/**`,
`crates/reborn-formats/**`, `crates/reborn-import/**`, `tools/**`,
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`.

## Livrables

1. `cargo test --locked -p reborn-app hud` pendant le travail.
2. Note `research/188-hud-barre-haut-2.md` + `docs/progress/relais-hud-barre-haut-2.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
