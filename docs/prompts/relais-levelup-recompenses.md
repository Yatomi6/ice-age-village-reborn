# Consigne · lot `levelup-recompenses` — les récompenses de niveau et la mise en page

Worktree `agent/levelup-recompenses`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-levelup-ui-2.md`, `relais-levelup-ui.md`,
`research/132-levelup-ui-2.md` et `research/129-levelup-ui.md` (les quatre lots
qui ont construit le panneau `0xb`).

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « C'est toujours mauvais : **les interfaces ne sont pas bien disposées et il
> en manque**, comme par exemple **celle avec les récompenses de niveau**. »

Deux symptômes sur le panneau `0xb` (montée de niveau) :

1. **la mise en page n'est pas celle de l'original** — des éléments sont mal
   placés ;
2. **il manque des éléments**, en particulier les **récompenses du niveau**.

## Ce qui est déjà en place (ne pas refaire)

- Composition des 74 fiches de `19_011` après l'init `005e0850` cas `0xb` ;
  fond `30_001` frame 0, planche `28_002` frame 183 (`0xb7`), décor `28_002`
  frame 85, bouton `28_000` frame 27, zone `18` (168 × 71), message `23`
  (795 × 103), fiches éteintes `[8, 10, 11, 12, 15, 16, 19, 21]`.
- Titre et chiffres du niveau centrés ensemble (frames des chiffres posées par
  `005e0850`, pas par la table) ; titre français = frame 80.
- Fermeture au clic dans la zone (`00553e64` → `005540c4` cas `0xb`).

## Ce qui manque, déjà nommé par les lots précédents (U038)

Le relais `levelup-ui-2` liste explicitement :

- **les récompenses : fiches 26 à 32** — jamais dessinées, le contenu n'est pas
  décodé ;
- **les sept cases de déblocage : fiches 47 à 60** et leur **bandeau
  « Unlocked » : fiche 61** ;
- **« LEVEL %d » : fiche 25**, sa position effective n'est pas établie
  (ancrée hors écran à `(-722, -410)` dans une lecture antérieure) ;
- la liste `UI+0x1d40` qui porte ces déblocages est construite par **`006b0210`**
  à partir de **`006aea64`** (filtre/prio des offres) — **à décoder** ;
- valeurs `+954` / `+b08` non établies ;
- le paquet et le centrage des fiches 4 à 7 pour les langues du HUD.

## Ce qu'il faut faire

1. **Décoder `006b0210` / `UI+0x1d40`** pour savoir **quelles récompenses**
   sont affichées au niveau 2 (combien, lesquelles, dans quel ordre).
2. **Dessiner les fiches 26 à 32** (récompenses), 47 à 60 / 61 (déblocages) et
   25 (LEVEL) avec leur **position et leur ancrage** de la source.
3. **Reprendre la mise en page** des éléments déjà dessinés si elle diffère —
   compare les ancrages calculés au binaire.

⚠️ Chaque élément peint doit citer la fonction et la branche qui l'affichent.
Si un contenu n'est pas démontrable (par exemple la liste des récompenses), ne
l'invente pas : dis ce qui reste à décompiler et propose `UNKNOWNS`.

## Outils

```bash
python3 tools/cases.py --addr 0x6b0210 --show --lines 120
python3 tools/cases.py --addr 0x6aea64 --show
python3 tools/cases.py --addr 0x5e0850 --show --lines 120
python3 tools/resumes.py --query récompense
python3 tools/correspondance.py --lookup 0x6b0210
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
⚠️ `/tmp` est un tmpfs de 7,5 Go : vérifie l'espace, supprime ta copie après.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/level_up.rs`,
`crates/reborn-app/src/loading/hud.rs`,
`research/138-levelup-recompenses.md`,
`docs/progress/relais-levelup-recompenses.md`.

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

**Livre du code** : les récompenses doivent apparaître. Note
`research/138-levelup-recompenses.md`, fichier de progression. Commits par
responsabilité. **Ne pousse pas, ne fusionne pas** : termine par le **SHA
complet** (`git rev-parse HEAD`), le résultat de `./dev check`,
`git log --oneline main..HEAD` et la **commande de lancement du jeu** recopiée en
clair, avec ce que le propriétaire doit voir.
