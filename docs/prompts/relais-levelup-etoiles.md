# Consigne · lot `levelup-etoiles` — couverture du panneau 0xb et étoiles bleues

Worktree `agent/levelup-etoiles`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-levelup-couverture.md` et
`research/151-levelup-couverture.md` (le lot précédent, fusionné : le fond est
étiré par `0054313c`), puis `relais-levelup-finition.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « Ce n'est toujours pas bon : **ça couvre vraiment tout l'écran**, et **il
> manque l'animation des étoiles bleues**. »

Deux points :

1. **la couverture** : le panneau couvre maintenant tout l'écran — est-ce correct
   ou trop ? Le lot précédent a étiré le fond `30_001` frame 0 (`783 × 591`,
   `word[28] = 3`) par `0054313c` (facteurs `UI+0x824 = DAT_01986960/960` et
   `UI+0x828 = DAT_0198695c/640`), soit 81,5 % de la largeur d'un écran 16:9.
   **Vérifie la valeur exacte** de `DAT_01986960`/`DAT_0198695c` et si l'étirement
   porte sur les deux axes ou sur un seul ;
2. **les étoiles bleues** : une animation manque. Cherche dans les assets du
   panneau (`19_011`, `24_001`, `30_001`, `36_004`, `28_002`, `28_000`) une
   animation « étoiles » (poussière scintillante ?) et la fiche qui la porte
   (`word[7]`).

## Pistes

- Le lot précédent a écrit `stretch()` : si l'étirement du fond couvre tout,
  c'est peut-être que **le fond ne devait pas** être étiré sur les deux axes, ou
  que l'ancre/le centrage est fausse (`0054313c` centre-t-il ?).
- Les **onze animations** de `24_001` (fiches 62–72) sont branchées : celles
  qu'on ne voit pas sont peut-être simplement cachées (derrière le fond ?
  alpha 0 ?), ou dans une autre planche (`24_004` ?) — vérifie leur position
  dans la table (`19_011`, fiches 62–72) et leur ordre de dessin.
- Si les étoiles ne sont pas dans `19_011`, cherche dans les autres plans
  liés à la montée de niveau (`006f9fc8`, `006b0210`, `00526f88`).

⚠️ Ne peins rien sans source : une valeur non démontrable va en `UNKNOWNS`.

## Outils

```bash
python3 tools/cases.py --addr 0x54313c --show
python3 tools/cases.py --addr 0x526f88 --show --lines 120
python3 tools/cases.py --addr 0x5e0850 --show --lines 120
python3 tools/resumes.py --query étoile
python3 tools/correspondance.py --lookup 0x54313c
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/level_up.rs`,
`crates/reborn-app/src/loading/hud.rs`,
`research/155-levelup-etoiles.md`,
`docs/progress/relais-levelup-etoiles.md`.

**Interdits** : `loading/intro.rs`, `village.rs`, `walkers.rs`, `birds.rs`,
`market.rs`, `coin_price.rs`, `companion.rs`, `quest.rs`,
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

Correctif + tests déterministes, note `research/155-levelup-etoiles.md`, fichier
de progression. Commits par responsabilité. **Ne pousse pas, ne fusionne pas** :
termine par le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD` et la **commande de lancement du
jeu** recopiée en clair, avec ce que le propriétaire doit voir.
