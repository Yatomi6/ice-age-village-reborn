# Consigne · lot `sid-marche-dialogue` — Sid glisse sans animation jusqu'au dialogue

Worktree `agent/sid-marche-dialogue`, créé sur `main` = `d18046f`. Tranche 1
ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-camera-dialogue-niveau2.md` (98 lignes, lot **intégré**)
et `docs/progress/relais-marche-statique.md` (69 lignes, lot **intégré**).

## Le retour du propriétaire (essai du 30 décembre, après `593b0a8`)

> « Les **mouvements de caméra sont bons**, mais **Sid fait un slide sans
> animation** pendant le moment entre le bouton CONTINUE du niveau 2 et le
> dialogue entre Manny et Sid. »

La caméra, elle, est validée : ne la touche pas (ni `Pan::glide`, ni
`focus_story_actor`).

## Le suspect, déjà localisé

`crates/reborn-app/src/loading/village.rs`, `place_second_story` (~l. 1156) :

```rust
if actor == 0 {
    let [x, y] = SECOND_STORY_POSITION_ACTOR0;
    walker.world = GRID.project([x as f32, y as f32]).map(|v| v as f32);
}
// 0071ed8c laisse le lecteur sur l'arrêt de la direction posée.
if let Some(frame) = walkers::animation(0, direction as u32, 0) {
    walker.animation = frame as usize;
}
```

La position est **écrite directement** (saut) et l'animation posée est celle de
**l'arrêt** (`animation(0, direction, 0)`) : d'où le « slide sans animation »
que voit le propriétaire.

## Ce qu'il faut établir, puis corriger

1. **Ce que fait le binaire entre `004d1858` (CONTINUE) et le dialogue** :
   - `0071ed54` (les poses intermédiaires) : y a-t-il un **déplacement pas à
     pas** avec la direction et les frames de **marche** (`walkers::animation`,
     index de marche) au lieu d'une écriture directe ?
   - `008699d4` (copie directe de l'ancre) : à quel moment exactement, et
     touche-t-elle la **position** de l'acteur ou seulement la caméra ?
   - Quel index d'animation le binaire laisse-t-il pendant ce déplacement :
     marche (frames de marche de la direction) ou arrêt ?
2. **Corrige** : remplacer le saut par le déplacement sourcé — soit en jouant
   la marche pendant le trajet (direction + frames de marche), soit en
   reproduisant les poses intermédiaires de `0071ed54`. Chiffre la durée et la
   vitesse si la source les donne ; si elle ne les donne pas, ne les invente
   pas : dis ce qui manque en `UNKNOWNS`.
3. **Ne casse rien** : les positions finales (`SECOND_STORY_POSITION_ACTOR0`),
   les directions (`SECOND_STORY_DIRECTIONS`), la caméra validée, la marche du
   village après le dialogue.

Tests déterministes attendus : pendant le trajet, l'animation de Sid est une
frame de **marche** de la bonne direction (pas la frame d'arrêt) ; à l'arrivée,
la frame d'arrêt ; la position finale est inchangée.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans
   `research/187-sid-marche-dialogue.md` puis `git commit`. Jamais plus de
   3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x71ed54 --show --lines 60
python3 tools/cases.py --addr 0x8699d4 --show --lines 40
python3 tools/cases.py --addr 0x4d1858 --show --lines 60
python3 tools/resumes.py --query marche | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/village.rs` ;
- `crates/reborn-app/src/loading/walkers.rs` ;
- un **nouveau** `research/187-sid-marche-dialogue.md` ;
- `docs/progress/relais-sid-marche-dialogue.md`.

**Interdits** : `hud.rs`, `quest.rs`, `intro.rs`, `level_up.rs`, `market.rs`,
`companion.rs`, `birds.rs`, `ecran_demarrage.rs`, `loading.rs`, `main.rs`,
`crates/reborn-core/**`, `crates/reborn-render/**`, `crates/reborn-formats/**`,
`crates/reborn-import/**`, `tools/**`, `Cargo.toml` / `Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`
(liste les entrées dans ton relais), `docs/progress/board.md`,
`docs/prompts/**`.

⚠️ `village.rs` est partagé avec d'autres lots (guidage caméra, quête) :
modification **localisée**, commits par responsabilité, zones touchées citées
dans le relais.

## Livrables

1. `cargo test --locked -p reborn-app loading::village` pendant le travail.
2. Note `research/187-sid-marche-dialogue.md` + `docs/progress/relais-sid-marche-dialogue.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
