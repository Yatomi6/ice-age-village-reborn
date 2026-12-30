# Consigne · lot `levelup-finition` — le panneau 0xb : les changements ne se voient pas

Worktree `agent/levelup-finition`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-levelup-proportions.md` et
`research/145-levelup-proportions.md` (le lot précédent, fusionné : fondu
350 ms, 11 animations `24_001`, proportions vérifiées), puis
`relais-levelup-recompenses-2.md` et `research/141-levelup-recompenses-2.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « Je ne vois pas les changements avancés par l'agent. »

Le lot précédent a ajouté un **fondu d'ouverture de 350 ms** et **11 animations
`24_001`** (fiches 62–72), et vérifié que les proportions sont conformes
(`0053f500` ne met pas à l'échelle, `0054313c` dessine à 1.0, les six sprites
ont `flags = 0x284d8d31`). **Rien de tout ça ne se voit à l'écran.**

## Ce qu'il faut vérifier, dans cet ordre

1. **Le code ajouté est-il atteint ?** Le panneau `0xb` passe-t-il vraiment par
   `LevelUp::draw` (celui qui applique le fondu et les animations) ou par un
   autre chemin (une autre couche, un dessin antérieur, `draws_p0_layer`, la
   garde `extra`) ? Mets un journal temporaire dans la branche qui applique le
   fondu et dans `anim_frame()`, lance, regarde.
2. **La base de temps** : le fondu utilise `elapsed` — est-ce la même horloge
   que celle qui alimente le panneau ? Un `elapsed` figé à 0 donnerait un
   panneau... invisible ou à l'arrêt. Vérifie que l'horloge avance pendant
   l'ouverture (`0055e500` : `UI+0x81c = t / 350`).
3. **L'alpha** : si le fondu démarre à 0 et que le temps ne progresse pas (ou
   que le panneau est dessiné une seule image), l'alpha reste à 0 — d'où
   « je ne vois rien ». Compare le chemin du client avec `0055e500`.
4. **Les animations** : `anim_frame()` boucle à 40 ms par unité — vérifie que
   les fiches 62–72 reçoivent un `elapsed` non nul et que leurs frames
   changent (au moins deux frames différentes).
5. Si le rendu est correct mais que le propriétaire ne voit rien, **ajoute dans
   ton relais une description précise de ce qui doit changer à l'écran**, pour
   qu'il puisse comparer (durée du fondu, apparition des éléments).

## Ce qui reste par ailleurs

Les points de mise en page signalés au lot précédent (éléments mal
proportionnés) ont été déclarés conformes par la source : s'ils ne le sont
toujours pas à l'écran, cherche **le facteur ou l'ancrage** qui diffère entre le
binaire et le client (largeur logique, `x * width / 960`, décalage des enfants
du fond).

## Outils

```bash
python3 tools/cases.py --addr 0x55e500 --show --lines 90
python3 tools/cases.py --addr 0x497640 --show
python3 tools/resumes.py --query niveau
python3 tools/correspondance.py --lookup 0x55e500
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/level_up.rs`,
`crates/reborn-app/src/loading/hud.rs`,
`research/146-levelup-finition.md`, `docs/progress/relais-levelup-finition.md`.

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

**Le changement doit être visible cette fois.** Note `research/146-levelup-finition.md`,
fichier de progression. Commits par responsabilité. **Ne pousse pas, ne fusionne
pas** : termine par le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD` et la **commande de lancement du
jeu** recopiée en clair, avec ce que le propriétaire doit voir.
