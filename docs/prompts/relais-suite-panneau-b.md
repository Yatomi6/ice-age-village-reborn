# Consigne · lot `suite-panneau-b` — le panneau de montée de niveau (0xb)

Worktree `agent/suite-panneau-b`. Tranche 1 ouverte. **Un seul point : la
suite du tutoriel.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-suite-cablage.md` (§ « Non vérifié et limites »),
[le digest F](../evidence/F-suite-niveau2.md), puis `research/112-suite-cablage.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le point de départ

La sortie du tutoriel est **câblée** dans le client (lot `suite-cablage`,
fusionné) : après la file `Exhausted`, `award_exit_xp` déclenche la montée au
niveau 2 (`00526f88`), le panneau **`0xb`** s'ouvre (`00497640`) et le second
dialogue (`004e7784` cas 2) enchaîne les sept répliques.

**Mais le panneau `0xb` n'est pas dessiné.** Sa composition n'est pas décodée :
le code journalise `panneau 0xb ouvert` et attend le relâchement suivant. La
commande native de fermeture (quel bouton) n'est pas établie non plus.

## À établir, dans cet ordre

1. **La composition du panneau `0xb`** : quelles fiches (quel asset `19_0xx`),
   quels textes `.LANG`, quelles images/frames, quelles positions. Passe par la
   table de dispatch des panneaux (voir `research/64-ui-panneaux.md`) et les
   fiches comme pour P19/P6.
2. **La commande de fermeture** : quel bouton, quel appel (`004bcc38(UI, 0xb, 0)`
   est déjà connu du lot précédent), et ce que le client doit faire ensuite
   (`after_level_panel_close` existe déjà).
3. **`0050b734(UI, 2, 0)`** : ses effets — `player+0x2e4/+0x2e8`, bit 0 de
   `UI+0x8e0` — ne sont pas modélisés (U038).

⚠️ Les drapeaux `UI+0xb34`, `UI+0x17f2`, `UI+0x11ff7` et le battement
`UI+0xcd1` bit 1 restent non établis (U038). **Ne les invente pas** : garde-les
en paramètres et complète U038 dans ta note.

## Outils

```bash
python3 tools/cases.py --addr 0x497640 --show
python3 tools/resumes.py --query panneau
python3 tools/cases.py --dossier 0xb
python3 tools/correspondance.py --lookup 0x497640
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`, `loading/intro.rs`,
un nouveau fichier sous `crates/reborn-app/src/loading/` (préfixe `level_up`),
`research/114-suite-panneau-b.md`, `docs/progress/relais-suite-panneau-b.md`.

**Interdits** : `loading/village.rs`, `loading/walkers.rs`, `loading/market.rs`,
`coin_price.rs`, `companion.rs`,
`crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
depuis le logo : six répliques → zoom → menu → boutique → pose → les deux
achats → file vidée → **le panneau de niveau doit s'afficher**, puis le second
dialogue.

Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Note `research/114-suite-panneau-b.md`, fichier de progression (résultat,
commandes, ce qui reste non vérifié, inconnues). Commits par responsabilité.
**Ne pousse pas, ne fusionne pas** : termine par le **SHA complet**
(`git rev-parse HEAD`), le résultat de `./dev check` et
`git log --oneline main..HEAD`.

**Commande de lancement du jeu** (à recopier dans ta réponse finale, avec ce que le propriétaire doit voir) :

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
