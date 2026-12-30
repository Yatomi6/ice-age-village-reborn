# Consigne · lot `v2-oiseaux` — V2, les oiseaux volent

Worktree `agent/v2-oiseaux`. Tranche 1 ouverte. **Un seul écart.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
[le digest V2](../evidence/V2-oiseaux.md) (commence par lui), puis
`docs/progress/relais-v1-collision.md` et `research/113-v1-collision.md`
(le circuit des marcheurs, désormais terminé : même fichier, même grammaire).

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## L'écart

> Le relevé : « **Les oiseaux volent.** » Rien n'est établi : ni le créateur,
> ni la mise à jour, ni la couche de dessin.

**Ne présume pas** qu'ils partagent le circuit des marcheurs : `006cc45c` ne
construit que des personnages, et la table Villager ne mentionne pas d'oiseau.

## Méthode conseillée

1. Chercher leur entrée de carte : `start.data` / `21_001`, noms `env_*`,
   `spe_*`, `fau_*` — `python3 tools/cases.py --dossier <nom>`.
2. Chercher la **mise à jour** : une boucle sur une liste d'objets (pas un
   acteur unique). `python3 tools/resumes.py --query oiseau`, puis
   `--query vol`, `--query trajectoire`.
3. Établir la **couche de dessin** (priorité, ordre, `+284`) avec
   [91-couches](../../research/91-couches.md) et le tri `0073b768` déjà porté
   par `village.rs` (`draw_order`).

## Outils

```bash
python3 tools/cases.py --addr 0x6cc45c --show          # le circuit voisin, pour comparaison
python3 tools/cases.py --tree 0x6cc45c --depth 1
python3 tools/cases.py --find 0x284 --limit 12
python3 tools/resumes.py --query vol
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`,
un nouveau fichier sous `crates/reborn-app/src/loading/` (préfixe `birds`),
`crates/reborn-core/src/anim.rs`,
`research/115-v2-oiseaux.md`, `docs/progress/relais-v2-oiseaux.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `market.rs`, `coin_price.rs`,
`companion.rs`, `loading/walkers.rs`,
`crates/reborn-core/src/{tutorial,quests,village,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

**Règle d'or** : une valeur sans source = pas de code + entrée `UNKNOWNS`. Si
le circuit des oiseaux ne peut pas être établi, livre la **preuve du chemin
manquant** — c'est un résultat valable.

Note `research/115-v2-oiseaux.md`, fichier de progression (résultat, commandes,
ce qui reste non vérifié, inconnues proposées). Commits par responsabilité.
**Ne pousse pas, ne fusionne pas** : termine par le **SHA complet**
(`git rev-parse HEAD`), le résultat de `./dev check` et
`git log --oneline main..HEAD`.

**Commande de lancement du jeu** (à recopier dans ta réponse finale, avec ce que le propriétaire doit voir) :

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

## Précision du propriétaire (essai du 30 décembre)

> « Les oiseaux identifiés **ne sont pas les bons**. Ceux qu'il faut identifier
> **volent occasionnellement au-dessus du village** — ce ne sont **pas des
> animaux à habitats**. »

Trois exclusions à ajouter aux pistes déjà écartées (`research/115`) :

- ce n'est **pas** un animal d'habitat (`ani_*` de `21_001`) ;
- ce n'est **pas** le décor ambiant de la neige (atlas `17_000`) ;
- ce n'est **pas** `env_footprintbird` (empreintes au sol).

C'est donc une **apparition occasionnelle au-dessus du village** : cherche un
**déclencheur temporel ou aléatoire** (un délai, une table de tirages) qui pose
un groupe d'objets au-dessus de la carte, puis une **trajectoire** (souvent une
translation ou une interpolation sur quelques secondes), puis la couche de
dessin (au-dessus du village, donc hors tri des bâtiments).
