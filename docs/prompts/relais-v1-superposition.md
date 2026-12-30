# Consigne · lot `v1-superposition` — superposition des occupants et des bâtiments

Worktree `agent/v1-superposition`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
[le digest V1](../evidence/V1-marcheurs.md), puis
`docs/progress/relais-v1-batiments.md`, `relais-v1-collision.md` et
`research/116-v1-batiments.md` (les lots précédents, fusionnés).

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « Il y a toujours des problèmes de superposition : **les entités qui marchent
> sur la même case**, et **les bâtiments au premier plan qui les recouvrent**. »

Deux symptômes, deux questions distinctes. Traite-les dans l'ordre, ne cherche
pas autre chose.

## 1. Les bâtiments au premier plan recouvrent les occupants

Le tri de dessin est `0073b768` (porté par `draw_order` dans `village.rs`), et
la clé de tri est `villager_key(priority, x, y)` :

```rust
(priority << 24) + (y as i32) << 12 + column
```

Le marcheur prend `PRIORITY = 3` (`0073b304`, `+0x284`), comme beaucoup
d'objets. **À établir par le binaire** :

- la **priorité réelle** du marcheur (`+0x284` posé par `0073b304` ou par la
  table `01934c40`) — si elle est plus basse que celle d'un bâtiment, le
  marcheur est dessiné *avant* ;
- la **valeur `y` employée** dans la clé : position monde, ligne de base du
  sprite, ou `+0x274` (la clé `+0x274` est déjà citée par le lot
  `v1-collision`) ;
- ce que fait l'original pour un bâtiment dont la case est *devant* le
  marcheur : c'est le tri par clé seule qui décide, vérifie qu'aucun décalage
  supplémentaire (hauteur de module, `+0x288/+0x28c`) n'intervient.

## 2. Deux occupants sur la même case

Le lot `v1-placement` avait établi que **l'original n'a pas de grille
d'occupation pour les acteurs** (`111-v1-placement.md` §3). Vérifie alors ce
qui empêche deux acteurs de se superposer dans le binaire : une **case cible
distincte** choisie par `0071bbb4` (deux cases libres dans l'axe), le test
`0071b70c` (arrivée), ou une **distance minimale** entre acteurs. Montre
laquelle des trois.

Si tu ne trouves rien, livre la preuve du chemin manquant (c'est un résultat
valable) et une entrée `UNKNOWNS`.

## Outils

```bash
python3 tools/cases.py --addr 0x73b304 --show
python3 tools/cases.py --addr 0x73b768 --show
python3 tools/cases.py --addr 0x71bbb4 --show
python3 tools/resumes.py --query priorité
python3 tools/correspondance.py --lookup 0x73b768
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
⚠️ `/tmp` est un tmpfs de 7,5 Go : vérifie l'espace avant une copie, et
supprime ta copie après.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`,
`crates/reborn-app/src/loading/walkers.rs`,
`crates/reborn-core/src/village.rs`,
`research/118-v1-superposition.md`, `docs/progress/relais-v1-superposition.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `market.rs`, `coin_price.rs`,
`companion.rs`,
`crates/reborn-core/src/{tutorial,quests,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + tests déterministes (clé de tri, deux acteurs jamais sur la même
case), note `research/118-v1-superposition.md`, fichier de progression.
Commits par responsabilité. **Ne pousse pas, ne fusionne pas** : termine par le
**SHA complet** (`git rev-parse HEAD`), le résultat de `./dev check` et
`git log --oneline main..HEAD`.

**Commande de lancement du jeu** (à recopier dans ta réponse finale, avec ce que le propriétaire doit voir) :

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
