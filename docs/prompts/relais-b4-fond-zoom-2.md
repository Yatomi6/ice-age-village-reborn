# Consigne · lot `b4-fond-zoom-2` — le fond de la boutique : échelle et acteurs

Worktree `agent/b4-fond-zoom-2`. Tranche 1 ouverte. **Un seul écart : B4.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-b4-fond-zoom.md` et `research/143-b4-fond-zoom.md` (le lot
précédent, fusionné), puis `relais-b4-fond-image.md` et
`relais-b4-fond-boutique.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « Ce n'est toujours pas bon, et **je confirme que l'on ne voit pas les
> personnages marcher quand la boutique est ouverte** dans le jeu original, et
> l'image n'est pas dans les bonnes proportions ou zoom, elle n'est pas
> correctement mise. »

Deux points :

1. **l'échelle du fond** n'est toujours pas la bonne ;
2. **les acteurs doivent disparaître** (le lot précédent a conclu qu'aucune
   garde n'existe dans l'APK — c'est **contredit par l'observation du
   propriétaire** : il faut trouver ce qui les retire vraiment).

## Point 1 — l'échelle du fond

Le lot précédent a calculé : pas du pavage = `168 × 2,0 × 0,7 = 235,2` et
`42 × 2,0 × 0,7 = 58,8` (frame 32 de `58_006` = deux bandes de 42, empilées à
42 d'écart), en appelant `0078b830/0078b868(0x20)` puis le facteur `+0x254` de
la feuille (2,0 pour `/58` entrée 6) puis `0,7`.

**Le propriétaire dit que ce n'est toujours pas ça.** Reprends le calcul :

- `0078b830/0078b868` appliquent-ils vraiment `+0x254` à la **taille** ou
  seulement à la **métrique** (comme le facteur 2,0 des marcheurs qui, lui, ne
  sert qu'à la métrique des frames — voir `research/107-v1-taille.md`) ? C'est
  la même confusion que celle qui avait rendu les marcheurs 2× trop grands ;
- vérifie la **taille à l'écran** attendue : la bande d'eau doit-elle couvrir
  exactement l'écran (1170 × 640) en un nombre entier de répétitions ?
- `DAT_019ac320` vaut 0,7 en boutique : est-ce le **seul** facteur (0,7 seul,
  pas 0,7 × 2,0) ?

## Point 2 — les acteurs en boutique

Le lot précédent a disculpé le drapeau `UI+0x1204f` (il ne commande qu'un filtre
par nom dans `00551f60`, que les acteurs ne rencontrent jamais) et affirme que
`00497fc8` insère bien marcheurs et critters en couche 0.

Or le propriétaire **ne les voit pas** dans l'original. Cherche ailleurs :

- **la mise à jour** : la marche (`0071ee64`) est-elle appelée quand un panneau
  est ouvert ? Un acteur figé peut disparaître du rendu par une garde de
  visibilité (`+0x2ac`, slot `+0x20`, `+0x2a0` pour le critter) ;
- **le dessin** : `0071c050` (marcheur) et `00713b44` (critter) lisent des
  gardes — le panneau au sommet (`UI+0x240`) ou l'état `UI+0xa45` y figurent-ils ?
- **la couche** : en boutique, `0052adb0` prend son `else` et appelle
  `0052b70c` puis… appelle-t-il encore `0052bde0` (objets triés) ? Vérifie
  l'ordre exact du bras « boutique » : le lot dit que le parcours est le même
  dans les deux bras — **prouve-le ou corrige-le**.
- enfin : le panneau P19 recouvre-t-il simplement tout l'écran (ce qui
  expliquerait qu'on ne les voie pas) ? Si oui, l'échelle du fond doit faire
  qu'il couvre l'écran.

## Outils

```bash
python3 tools/cases.py --addr 0x51f60 --show --lines 100
python3 tools/cases.py --addr 0x7079c --show
python3 tools/cases.py --addr 0x71c050 --show --lines 60
python3 tools/resumes.py --query boutique
python3 tools/correspondance.py --lookup 0x551f60
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`,
`research/147-b4-fond-zoom-2.md`, `docs/progress/relais-b4-fond-zoom-2.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `walkers.rs`, `birds.rs`,
`market.rs`, `coin_price.rs`, `companion.rs`, `level_up.rs`, `quest.rs`,
`crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`,
boutique ouverte.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + tests déterministes (taille du pavage, aucun acteur en boutique,
village intact à la fermeture), note `research/147-b4-fond-zoom-2.md`, fichier
de progression. Une valeur sans source = pas de code + `UNKNOWNS`. Commits par
responsabilité. **Ne pousse pas, ne fusionne pas** : termine par le **SHA
complet** (`git rev-parse HEAD`), le résultat de `./dev check`,
`git log --oneline main..HEAD` et la **commande de lancement du jeu** recopiée en
clair, avec ce que le propriétaire doit voir.
