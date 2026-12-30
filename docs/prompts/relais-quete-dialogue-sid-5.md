# Consigne · lot `quete-dialogue-sid-5` — la réplique de Sid : sonder, puis corriger

Worktree `agent/quete-dialogue-sid-5`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-quete-dialogue-sid-3.md` (81 lignes, lot intégré) et
`research/193-quete-dialogue-sid-3.md`.

## Le retour du propriétaire (essai du 30 décembre, après `0fad73b`)

> « Il n'y a **toujours pas** la fenêtre de dialogue avec Sid. »
> Capture de l'original :
> `/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_21-10-22-waydroid.png`
> (1305 × 662, hors dépôt).

Le lot `quete-dialogue-sid-4` a **devancier** : il a posé des sondes et buté sur
sa fenêtre de contexte avant de conclure. **Ses sondes sont déjà dans ce
worktree** (fusionnées, commit `58bd4e1`), et les tests passent (149).

## Les sondes déjà en place (à lire, pas à réécrire)

`crates/reborn-app/src/loading/hud.rs` :

- `point(code)` dans `draw` : marque chaque sortie anticipée (`0x81` entrée,
  `0x82` petite taille, `0x83` file P55 qui affiche encore des lignes, `0x84`
  panneau de quête, `0x85` après le panneau, `0x86` panneau P6, `0x87` sortie
  de la porte `draws_p0_layer`, `0x88` après la couche P0, `0x89` sans police).
  Le journal affiche `U042 · draw : point 0x..` seulement au changement.
- just avant l'appel à `quest_greeting_due`, le triplet
  `U042 · réplique de Sid : retour=… offerte=… montrée=… widget=…` est journalisé
  au changement de clé (bit 0 retour, bit 1 offerte, bit 2 montrée).
- champ `quest_diag: Cell<u8>` pour ne pas inonder le journal.

## Ce qu'il faut faire

1. **Lance le jeu**, avance jusqu'au niveau 2 puis au retour au village, et
   **lis le journal** : donne la dernière ligne `U042 · draw : point …` et la
   dernière ligne `U042 · réplique de Sid : …`. Elles disent exactement où la
   réplique est masquée et laquelle des trois conditions manque.
   Commande :
   ```bash
   bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
   ```
   Si tu ne peux pas ouvrir de fenêtre, utilise le test ignoré existant
   (`the_sid_greeting_widget_loads_from_the_cache`) avec `REBORN_TEST_CACHE`.
2. **Corrige** la cause identifiée (ordre des conditions, retour anticipé, offre
   pas encore posée, `quest_dialogue` absent…), avec un test déterministe : la
   réplique s'affiche une fois au retour au village, disparaît au premier clic,
   **sans ouvrir P24**.
3. **Retire les sondes** avant le commit final (elles sont du diagnostic :
   remets `draw` et `quest_greeting_due` propres, sans `point()` ni `quest_diag`).
4. Si la cause est contraire à la source (le binaire n'affiche rien ici) :
   ne code pas, `UNKNOWNS` chiffré avec la ligne de journal qui le prouve.

⚠️ Ne casse pas : P24 au clic sur la bulle, la barre du HUD, le panneau 0xb, la
caméra, la marche, l'achat du bébé.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans
   `research/201-quete-dialogue-sid-5.md` puis `git commit`. Jamais plus de
   3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/hud.rs` ;
- `crates/reborn-app/src/loading/intro.rs` ;
- un **nouveau** `research/201-quete-dialogue-sid-5.md` ;
- `docs/progress/relais-quete-dialogue-sid-5.md`.

**Interdits** : `quest.rs`, `village.rs`, `walkers.rs`, `level_up.rs`,
`market.rs`, `companion.rs`, `birds.rs`, `ecran_demarrage.rs`, `loading.rs`,
`main.rs`, `crates/reborn-core/**`, `crates/reborn-render/**`,
`crates/reborn-formats/**`, `crates/reborn-import/**`, `tools/**`,
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`.

## Livrables

1. `cargo test --locked -p reborn-app` pendant le travail.
2. Note `research/201-quete-dialogue-sid-5.md` + `docs/progress/relais-quete-dialogue-sid-5.md`
   (avec la ligne de journal qui a servi de preuve).
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
