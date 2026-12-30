# Consigne · lot `quete-dialogue-sid-5` — la réplique de Sid : lire le journal, corriger

Travaille en français. Lis `AGENTS.md`. **Les sondes sont déjà dans ton
worktree** (commit `58bd4e1`), et les tests passent.

## Le problème

Au retour au village après le niveau 2, la **réplique de Sid** (« clique sur la
quête », clé `.LANG` `TutorialsTutorial_Quest_QuestGiver`, widget P55) n'apparaît
pas. Le lot `quete-dialogue-sid-3` a tout construit (widget, texte, mesures) ;
il manque juste l'affichage.

## Les sondes déjà posées (dans `crates/reborn-app/src/loading/hud.rs`)

- `point(code)` dans `draw` : journalise **chaque sortie anticipée** —
  `U042 · draw : point 0x81|0x82|0x83|0x84|0x85|0x86|0x87|0x88|0x89`.
- Avant `quest_greeting_due`, le triplet :
  `U042 · réplique de Sid : retour=… offerte=… montrée=… widget=…`

## Fais exactement ceci, dans cet ordre

1. `grep -n "U042" crates/reborn-app/src/loading/hud.rs` (40 lignes max).
2. Lance le jeu et va jusqu'au niveau 2 / retour au village :
   `bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
   → **donne les deux dernières lignes `U042 · …`** dans ta note. Elles disent
   où le dessin sort et laquelle des trois conditions manque.
   (Pas d'affichage possible ? Utilise le test ignoré
   `the_sid_greeting_widget_loads_from_the_cache` avec `REBORN_TEST_CACHE`.)
3. Corrige la cause exacte que le journal montre (ordre des conditions, retour
   anticipé, offre pas encore posée, `quest_dialogue` absent), avec un test
   déterministe : la réplique s'affiche une fois au retour au village,
   disparaît au premier clic, **sans ouvrir P24**.
4. **Retire les sondes** avant le commit final (`point`, `quest_diag`, les deux
   `eprintln!` U042).
5. Si la source dit que rien ne doit s'afficher ici : ne code pas, `UNKNOWNS`
   avec la ligne de journal comme preuve.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/201-quete-dialogue-sid-5.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`, `intro.rs`,
`research/201-quete-dialogue-sid-5.md`,
`docs/progress/relais-quete-dialogue-sid-5.md`.

**Interdits** : tout le reste (`quest.rs`, `village.rs`, `walkers.rs`,
`level_up.rs`, `market.rs`, `companion.rs`, `birds.rs`, `ecran_demarrage.rs`,
`loading.rs`, `main.rs`, `crates/reborn-core/**`, `crates/reborn-render/**`,
`crates/reborn-formats/**`, `crates/reborn-import/**`, `tools/**`,
`Cargo.toml`/`Cargo.lock`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `docs/prompts/**`).

## Livrables

`cargo test --locked -p reborn-app` pendant le travail ; **`./dev check`** une
seule fois à la fin ; commits par responsabilité ; **ne pousse pas, ne fusionne
pas**. Termine par : SHA complet (`git rev-parse HEAD`), résultat de
`./dev check`, `git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de
lancement.
