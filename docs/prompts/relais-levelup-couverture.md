# Consigne · lot `levelup-couverture` — couverture du panneau 0xb et animations restantes

Worktree `agent/levelup-couverture`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-levelup-finition.md` et `research/146-levelup-finition.md`
(le lot précédent, fusionné : le panneau se charge de nouveau, les étincelles et
le fondu se voient), puis `relais-levelup-proportions.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « C'est bon pour les **étincelles**, mais **l'UI ne couvre pas comme il
> faut**, et **il n'y a pas toutes les autres animations**. »

Deux points :

1. **la couverture** — le panneau ne couvre pas l'écran comme dans l'original
   (fond, bandeau, largeur ?) ;
2. **les animations manquantes** — seules les étincelles (et le fondu) jouent ;
   les autres anims de `24_001` (fiches 62–72) ne se voient pas.

## Pistes

1. **Couverture** : le fond du panneau (`30_001` frame 0) fait-il toute la
   surface (960 × 640 logique, étiré à l'écran) ? Vérifie ses bornes et son
   ancrage dans `19_011` (fiche 24) ; regarde `0053f500` (échelle) et le
   centrage `0054313c`. Compare avec le panneau P19 (qui couvre l'écran) et
   `005f68d0` (le voile des panneaux `0x1e`, `0x2c`, `0x39` — il n'y en a pas
   pour `0x0b`, mais vérifie).
2. **Animations** : `compose()` lit `word[7]` (`anim = 2, 3, 4, 5, 6`) pour les
   fiches 62–72. Vérifie que **chaque** fiche reçoit bien une animation
   (`word[7]` ≠ 0) et que `anim_frame` boucle à 40 ms par unité
   (`FUN_00553e64`, `0x28`). Une frame vide (bornes 0 × 0) existe dans
   l'animation : le lot précédent l'a écartée du chargement — vérifie qu'elle ne
   fige pas la boucle.
3. **Où sont les autres animations** : d'autres fiches (bouton 17, bandeau
   `36_004`, planche 9) peuvent aussi porter une animation — vérifie leur
   `word[7]`.

## Outils

```bash
python3 tools/cases.py --addr 0x5e0850 --show --lines 120
python3 tools/cases.py --addr 0x553e64 --show
python3 tools/cases.py --addr 0x53f500 --show --lines 60
python3 tools/resumes.py --query animation
python3 tools/correspondance.py --lookup 0x553e64
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/level_up.rs`,
`crates/reborn-app/src/loading/hud.rs`,
`research/151-levelup-couverture.md`,
`docs/progress/relais-levelup-couverture.md`.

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

Correctif + tests déterministes, note `research/151-levelup-couverture.md`,
fichier de progression. Une valeur sans source = pas de code + `UNKNOWNS`.
Commits par responsabilité. **Ne pousse pas, ne fusionne pas** : termine par le
**SHA complet** (`git rev-parse HEAD`), le résultat de `./dev check`,
`git log --oneline main..HEAD` et la **commande de lancement du jeu** recopiée en
clair, avec ce que le propriétaire doit voir.
