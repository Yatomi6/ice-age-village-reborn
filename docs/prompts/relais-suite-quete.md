# Consigne · lot `suite-quete` — faire apparaître la quête après le second dialogue

Worktree `agent/suite-quete`. Tranche 1 ouverte. **Un seul point : la suite du
tutoriel.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-suite-dialogue-2.md` et `research/131-suite-dialogue-2.md`
(le lot précédent : la chaîne d'ouverture de quête est modélisée et
journalisée), puis `docs/progress/relais-suite-cablage.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire

> « Il ne se passe toujours rien après le dialogue d'après le passage au niveau
> 2. **Normalement, une quête devient disponible.** »

Le lot précédent a établi que la vraie suite est l'**ouverture d'une quête** :
`006c57b8` → `006c9af0` → `006ca0c0` (prérequis) → `006ca48c` ouvre la quête
dont les conditions sont réunies et émet `Quest_NewQuest`. **À niveau 2, la
seule quête de `21_003` qui passe est `Breeding1` (la nurserie).**

Elle est aujourd'hui **journalisée**, pas affichée.

## Ce qu'il faut faire

1. **Rendre la quête visible** : ce que l'original montre quand une quête
   s'ouvre — la **bulle de consigne** (`TutorialsTutorial_Quest_*`, voir les
   clés `.LANG`), le **panneau de quête** (`006ce860`), et/ou l'onglet de
   quêtes du HUD. Établis par la source laquelle de ces surfaces apparaît à ce
   moment, et dessine-la.
2. **Le suivi** : la consigne doit pointer ce que dit la quête (déjà décodé
   pour les quêtes du tutoriel ? voir `research/86-consigne-animal.md` et
   `research/92-marcheurs.md`).
3. **Le déclencheur** : vérifie que `unlocked_quests` rend bien `Breeding1` au
   niveau 2 sur le profil neuf, et que l'appel se fait **après** la fermeture
   du panneau `0xb` et **avant/après** le second dialogue selon l'original
   (`004d1858` appelle `006c57b8` avant `004e7784`).
4. **Ne pas casser** le reste : le second dialogue et le panneau de niveau sont
   validés visuellement.

## Outils

```bash
python3 tools/cases.py --addr 0x6ce860 --show
python3 tools/cases.py --addr 0x6ca48c --show
python3 tools/cases.py --addr 0x6c57b8 --show
python3 tools/resumes.py --query quête
python3 tools/correspondance.py --lookup 0x6ca48c
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
⚠️ `/tmp` est un tmpfs de 7,5 Go : vérifie l'espace, supprime ta copie après.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`, `loading/intro.rs`,
`crates/reborn-app/src/loading/quest.rs` (nouveau, si utile),
`crates/reborn-core/src/quests.rs`, `crates/reborn-core/src/tutorial.rs`,
`research/135-suite-quete.md`, `docs/progress/relais-suite-quete.md`.

**Interdits** : `loading/village.rs`, `walkers.rs`, `market.rs`,
`coin_price.rs`, `companion.rs`, `level_up.rs`,
`crates/reborn-core/src/{village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
jusqu'au second dialogue **et au-delà**.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

**Livre du code visible** : la quête doit apparaître (bulle, panneau ou onglet)
après le second dialogue. Une valeur sans source = pas de code + `UNKNOWNS`.
Note `research/135-suite-quete.md`, fichier de progression. Commits par
responsabilité. **Ne pousse pas, ne fusionne pas** : termine par le **SHA
complet** (`git rev-parse HEAD`), le résultat de `./dev check`,
`git log --oneline main..HEAD` et la **commande de lancement du jeu** (recopiée
en clair dans ta réponse finale) avec ce que le propriétaire doit voir.
