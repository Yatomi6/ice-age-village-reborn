# Consigne · lot `levelup-proportions` — proportions et animations du panneau 0xb

Worktree `agent/levelup-proportions` (reprise dans le même worktree que
`levelup-recompenses-2`). Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-levelup-recompenses-2.md`,
`relais-levelup-recompenses.md`, `research/141`, `138`, `132`, `129`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « C'est mieux mais pas encore bon : **j'ai l'impression qu'il y a tous les
> éléments, mais ils sont mal proportionnés**, et **il n'y a pas les
> animations**. »

Deux points, dans cet ordre :

1. **les proportions** — les éléments sont là mais mal dimensionnés ;
2. **les animations** — le panneau est animé dans l'original, il ne l'est pas
   chez nous.

## Piste pour les proportions

Les lots précédents ont fixé **l'échelle du panneau à `1.0`** en s'appuyant
sur `0053f500` (« ne rétrécit que si l'échelle vaut 0 »). **Vérifie cette
conclusion** : `0053f500` peut appliquer une échelle *uniforme* (ratio entre la
taille native et l'écran 960 × 640) que le client ne reproduit pas — c'est
exactement le genre de facteur qui laisse tous les éléments présents mais
mal proportionnés.

Regarde aussi :

- la **largeur logique** du panneau (P19 calcule `x * width / 960`) — la même
  base doit servir ici ;
- les **enfants du fond** (le décalage des enfants de la fiche du fond, déjà
  corrigé au lot 141) ;
- l'échelle des **sprites** (`Sheet::factor`, `004c78b8` = 0,5, le facteur du
  groupe `006e1f58`) : le panneau 0xb utilise `30_001`, `36_004`, `28_002`,
  `28_000` — vérifie le facteur de chacun.

## Piste pour les animations

- Les sprites du panneau peuvent avoir une **animation** (`aframes`,
  `DEFAULT_TICK_MS` = 33 ms, `Timeline`) : le client n'en joue peut-être
  aucune. Cherche les `anims` de `30_001`, `36_004`, `28_002`, `28_000` et ce
  que `0054313c` / le lecteur `0055e500` passe comme `elapsed`.
- Le **bouton** (fiche 17, `28_000` frame 27) et le **bandeau** `36_004`
  (frames 11/0/0/0) peuvent être animés (apparition, pulsation).
- Une **animation d'ouverture** du panneau existe peut-être aussi (durée,
  courbe) : voir `UI+0xabe` (`004bcc38(UI, 0xb, 0)` pose `0x100`).

## Règle

Chaque valeur (échelle, durée, frame) doit citer la fonction et la branche qui
l'appliquent. Si une animation n'est pas démontrable, dis-le et propose
`UNKNOWNS` — **ne l'invente pas**.

## Outils

```bash
python3 tools/cases.py --addr 0x53f500 --show --lines 60
python3 tools/cases.py --addr 0x54313c --show
python3 tools/cases.py --addr 0x55e500 --show --lines 90
python3 tools/resumes.py --query animation
python3 tools/correspondance.py --lookup 0x53f500
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/level_up.rs`,
`crates/reborn-app/src/loading/hud.rs`,
`research/145-levelup-proportions.md`,
`docs/progress/relais-levelup-proportions.md`.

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

Correctif + tests déterministes (échelle, animation), note
`research/145-levelup-proportions.md`, fichier de progression. Commits par
responsabilité. **Ne pousse pas, ne fusionne pas** : termine par le **SHA
complet** (`git rev-parse HEAD`), le résultat de `./dev check`,
`git log --oneline main..HEAD` et la **commande de lancement du jeu** recopiée en
clair, avec ce que le propriétaire doit voir.
