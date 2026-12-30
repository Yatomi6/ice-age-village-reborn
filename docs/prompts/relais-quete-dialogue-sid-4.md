# Consigne · lot `quete-dialogue-sid-4` — la réplique de Sid ne s'affiche toujours pas

Worktree `agent/quete-dialogue-sid-4`, créé sur `main` = `ea95ca3`. Tranche 1
ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-quete-dialogue-sid-3.md` (81 lignes, lot **intégré**) et
`research/193-quete-dialogue-sid-3.md` (91 lignes).

## Le retour du propriétaire (essai du 30 décembre, après `0fad73b`)

> « Il n'y a **toujours pas** la fenêtre de dialogue avec Sid. »
> Capture de l'original :
> `/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_21-10-22-waydroid.png`
> (la même que `/tmp/pi-clipboard-43fe059d-…png`, 1305 × 662, hors dépôt).

Le lot précédent a **tout construit** : widget P55 (`19_055`), portrait
`26_003` frames 8/9, bulle `28_002` frames 58/59/60, queue `24_004`, flèche
`28_000` frame 36, texte `1_000`, clé `.LANG` **`TutorialsTutorial_Quest_QuestGiver`**
(sa valeur anglaise correspond mot pour mot à la capture), mesures
(panneau 536 × 196, remplissage 515 × 175, pas de ligne 27). Il ne se voit pas.

## Le code à examiner (c'est là que ça coince)

`crates/reborn-app/src/loading/hud.rs` :

```rust
let quest_dialogue = super::Dialogue::quest_giver(cache, lang, header, mapping, advances);   // l. 375
...
quest_dialogue: std::cell::RefCell::new(quest_dialogue),                                      // l. 517
quest_greeting: Cell::new(false),                                                             // l. 518
```

et, dans `draw` (~l. 736) :

```rust
if quest_greeting_due(
        self.second.borrow().as_ref().is_some_and(|second| !second.shows_lines()),
        self.quest_offer.get().is_some(),
        self.quest_greeting.get()) {
    if let Some(dialogue) = self.quest_dialogue.borrow_mut().as_mut() {
        dialogue.reopen(elapsed);
        self.quest_greeting.set(true);
    }
}
if self.quest_greeting.get() {
    if let Some(dialogue) = self.quest_dialogue.borrow().as_ref() {
        if !dialogue.closed() { dialogue.draw_widget(screen, size, elapsed); }
    }
}
```

## Ce qu'il faut établir, dans l'ordre

1. **`quest_dialogue` est-il `None` ?** `Dialogue::quest_giver(...)` rend
   `Option` : s'il échoue (sprite/planche absente du cache, clé `.LANG`
   introuvable, font), la réplique ne s'affiche **jamais** et rien ne le dit.
   Ajoute un journal qui dit lequel des quatre arguments manque, et donne la
   raison exacte.
2. **`quest_greeting_due` se déclenche-t-il ?** Ses trois entrées :
   - `second … !shows_lines()` : à cet instant, le `second` (file P55) est-il
     encore en train d'afficher des lignes ? Peut-être que la condition n'est
     jamais vraie quand l'offre arrive, ou l'inverse ;
   - `quest_offer.get().is_some()` : l'offre est-elle déjà posée à ce moment
     (ordre entre `open_quests` et le retour au village) ?
   - `quest_greeting` déjà vrai (posé ailleurs ?).
   Journalise les trois à chaque image et dis laquelle bloque.
3. **Le dessin est-il atteint ?** Où se situe le bloc dans `draw` par rapport
   aux retours anticipés (panneau 0xb, panneau de quête, marché, couche P0) :
   est-il masqué par un `return` plus haut ?
4. **Corrige ce qui bloque**, avec un test déterministe (le bloc s'affiche une
   fois au retour au village, disparaît au premier clic, **sans ouvrir P24**).

⚠️ Ne casse pas : P24 au clic sur la bulle, la barre du HUD, le panneau 0xb, la
caméra, la marche, l'achat du bébé.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans
   `research/200-quete-dialogue-sid-4.md` puis `git commit`. Jamais plus de
   3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
grep -n "quest_greeting\|quest_dialogue" crates/reborn-app/src/loading/hud.rs
python3 tools/cases.py --addr 0x6c7be0 --show --lines 40
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`. Capture de l'original :
`/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_21-10-22-waydroid.png`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/hud.rs` ;
- `crates/reborn-app/src/loading/intro.rs` ;
- un **nouveau** `research/200-quete-dialogue-sid-4.md` ;
- `docs/progress/relais-quete-dialogue-sid-4.md`.

**Interdits** : `quest.rs`, `village.rs`, `walkers.rs`, `level_up.rs`,
`market.rs`, `companion.rs`, `birds.rs`, `ecran_demarrage.rs`, `loading.rs`,
`main.rs`, `crates/reborn-core/**`, `crates/reborn-render/**`,
`crates/reborn-formats/**`, `crates/reborn-import/**`, `tools/**`,
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`.

## Livrables

1. `cargo test --locked -p reborn-app` pendant le travail.
2. Note `research/200-quete-dialogue-sid-4.md` + `docs/progress/relais-quete-dialogue-sid-4.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
