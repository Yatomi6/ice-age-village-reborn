# Consigne · lot `camera-dialogue-niveau2` — la caméra ne bouge pas pendant le dialogue Sid / Manny

Worktree `agent/camera-dialogue-niveau2`, créé sur `main` = `fe8c357`. Tranche 1
ouverte. **Un seul écart : V7.**

Travaille en français. Lis `AGENTS.md` puis `docs/progress/relais-quete-bulle-sid-3.md`
(62 lignes) et `docs/progress/relais-marche-statique.md` (69 lignes, lot
**intégré**).

## Le retour du propriétaire (essai du 30 décembre)

> « Après le niveau 2, **la caméra n'a pas à bouger** avec le dialogue entre
> Sid et Manny. »

## Ce qui est en place (à vérifier, pas à croire)

`crates/reborn-app/src/loading/village.rs`, `focus_story_actor` (~l. 1345) :

```rust
herd.stop(actor, now);
if let Some(zoom) = self.passage.last_zoom.get() {
    let center = vec2(x, y - quest::FOCUS_LIFT as f32 / zoom);
    self.pan.set(Some(Pan::new(center)));
}
```

`quest::FOCUS_LIFT = 640 >> 2` (160) vient de `00499958` :
`DAT_0198695c >> 2` divisé par l'échelle au-dessus du point de l'acteur.
C'est ce `pan` qui **déplace la caméra** aujourd'hui, à chaque appel de
`006f611c` → `00499958`.

## Ce qu'il faut établir

1. **Est-ce que le binaire recentre vraiment la vue sur cette étape ?** Relis
   `006f611c` et `00499958` : le `008699d4` (copie directe de l'ancre) est-il
   appliqué pour **cette** action de file (le dialogue Sid / Manny), ou
   seulement pour une action de focus (P24 par exemple) ? Cite l'adresse de la
   branche qui écrit la caméra.
2. **La condition** : si le binaire recentre, à quelle action exactement ? Si
   le propriétaire constate que la caméra ne doit pas bouger pendant le
   dialogue, c'est probablement que l'action concernée **n'écrit pas** l'ancre —
   prouve-le et retire le `pan` pour ce cas (sans le retirer pour l'autre).
3. **Le reste ne change pas** : le porteur s'arrête (`herd.stop`), le zoom ne
   change pas, le dialogue s'ouvre (lot `quete-dialogue-sid` en cours, ne le
   touche pas).

Tests déterministes attendus : `focus_story_actor` sur l'acteur du dialogue →
`self.pan` reste `None` (ou inchangé) ; sur l'action de focus retenue → pan
posé comme aujourd'hui.

⚠️ `village.rs` est partagé avec d'autres lots (quête, marche) : modification
**localisée**, commit par responsabilité, zones touchées citées dans le relais.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans
   `research/184-camera-dialogue-niveau2.md` puis `git commit`. Jamais plus de
   3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x6f611c --show --lines 40
python3 tools/cases.py --addr 0x49958 --show --lines 40
python3 tools/resumes.py --query caméra | head -20
grep -rn "focus_story_actor" crates/reborn-app/src/ | head
```

Dump : `~/tmp/reborn-exports/all.txt`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/village.rs` ;
- un **nouveau** `research/184-camera-dialogue-niveau2.md` ;
- `docs/progress/relais-camera-dialogue-niveau2.md`.

**Interdits** : `hud.rs`, `quest.rs`, `intro.rs`, `walkers.rs`, `level_up.rs`,
`market.rs`, `companion.rs`, `birds.rs`, `ecran_demarrage.rs`, `loading.rs`,
`main.rs`, `crates/reborn-core/**`, `crates/reborn-render/**`,
`crates/reborn-formats/**`, `crates/reborn-import/**`, `tools/**`,
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`.

## Livrables

1. `cargo test --locked -p reborn-app loading::village` pendant le travail.
2. Note `research/184-camera-dialogue-niveau2.md` + `docs/progress/relais-camera-dialogue-niveau2.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
