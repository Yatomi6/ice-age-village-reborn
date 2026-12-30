# Consigne · lot `levelup-ui-2` — l'écran de montée de niveau reste imparfait

Worktree `agent/levelup-ui-2`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-levelup-ui.md` et `research/129-levelup-ui.md` (le lot
précédent a corrigé les chiffres « LEVEL 000 »), puis
`docs/progress/relais-suite-panneau-b.md` et `research/114-suite-panneau-b.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire

> « L'écran de l'augmentation de niveau n'est pas bon, il est bogué. »

Le premier lot `levelup-ui` a corrigé un défaut réel (les chiffres du niveau
venaient de `005e0850` cas `0xb` et non de la table, ce qui donnait
« LEVEL 000 »). **Le propriétaire juge encore l'écran incorrect** : il reste
quelque chose à trouver.

Le lot précédent a aussi écrit un tableau de conformité (ancrages, échelle,
centrage, ordre de dessin, `DISABLED`, clé `MessageLevel_<niveau>`, `hit()`) :
lis-le, il dit ce qui a déjà été vérifié.

## Pistes encore ouvertes

1. **Les éléments non dessinés faute de source (U038)** : les sept cases de
   déblocage (fiches 47 à 60), le bandeau « Unlocked » (fiche 61) et le
   « LEVEL %d » (fiche 25). Si l'écran original les affiche, c'est
   probablement ce qui manque — la liste `UI+0x1d40` de `006b0210` (construite
   depuis `006aea64`) reste à décoder.
2. **Le fond et le bandeau** : `30_001` frame 0, `36_004` frames 11/0/0/0 — la
   frame choisie est-elle celle de l'original à cette étape ?
3. **Les 74 fiches de `19_011`** : le lot précédent a couvert la composition ;
   vérifie les fiches `DISABLED` `[8, 10, 11, 12, 15, 16, 19, 21]` une par une
   contre `005e0850` cas `0xb`.
4. **L'échelle et la projection** : `0053f500` ne rétrécit que si l'échelle
   vaut 0 ; notre client a choisi `1.0`. Vérifie la valeur réelle dans le
   cas `0xb`.

## Outils

```bash
python3 tools/cases.py --addr 0x5e0850 --show --lines 120
python3 tools/cases.py --addr 0x6b0210 --show
python3 tools/resumes.py --query niveau
python3 tools/correspondance.py --lookup 0x5e0850
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
⚠️ `/tmp` est un tmpfs de 7,5 Go : vérifie l'espace, supprime ta copie après.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/level_up.rs`,
`crates/reborn-app/src/loading/hud.rs`,
`research/132-levelup-ui-2.md`, `docs/progress/relais-levelup-ui-2.md`.

**Interdits** : `loading/intro.rs`, `village.rs`, `walkers.rs`, `market.rs`,
`coin_price.rs`, `companion.rs`,
`crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
jusqu'à la montée de niveau.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

**Livre du code corrigé**, chaque défaut identifié → une ligne corrigée + un
test. Ce qui reste non établi va en `UNKNOWNS`. Note
`research/132-levelup-ui-2.md`, fichier de progression. Commits par
responsabilité. **Ne pousse pas, ne fusionne pas** : termine par le **SHA
complet** (`git rev-parse HEAD`), le résultat de `./dev check`,
`git log --oneline main..HEAD` et la **commande de lancement du jeu** avec ce
que le propriétaire doit voir.
