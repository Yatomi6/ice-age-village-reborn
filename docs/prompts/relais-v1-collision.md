# Consigne · lot `v1-collision` — les occupants traversent les éléments

Worktree `agent/v1-collision`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
[le digest V1](../evidence/V1-marcheurs.md), puis
`docs/progress/relais-v1-placement.md` et `research/111-v1-placement.md`
(le lot précédent, fusionné : les deux acteurs ont retrouvé leur place et
marchent).

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire

> « Ça ne va pas encore : les entités **passent à travers des éléments sur la
> carte**, comme les habitats. »

## Le suspect, dans notre code

`crates/reborn-app/src/loading/walkers.rs` :

```rust
pub(super) fn passable(cell: u32) -> bool {
    (cell & 1 != 0 || cell & 0x800 != 0 || cell == 2) && cell & 0x400 == 0
}
```

et, dans la construction de la grille (`village_cells`) :

```rust
(2, 2) => Some(0x802)      // collision() pour les éléments type 2 sous-type 2
```

`0x802` **contient le bit `0x800`** → `passable` rend **vrai**. Autrement dit :
un élément de type `(2, 2)` — un habitat — est franchissable dans notre client.
C'est exactement le symptôme.

**Trois questions à trancher par le binaire** (dans cet ordre) :

1. **Que signifie réellement le bit `0x800` dans `0071f2d8`** ? Notre lecture
   dit « bit `0x800` → franchissable ». Si c'est un bit d'un autre sens
   (décor sans collision, ou « occupé par un acteur »), la condition est mal
   recopiée. `0071f2d8` n'est **pas dans le dump** : `DecompNew.java` sur une
   copie jetable, `-noanalysis` (commandes exactes dans `AGENTS.md`).
2. **Le masque `0x802` de `006e21f8`/collision est-il le bon pour `(2, 2)` ?**
   Vérifie d'où vient `0x802` et si un habitat ne devrait pas porter `0x46`
   comme les types 0..4.
3. **La grille est-elle seulement celle des cellules ?** L'original n'a pas de
   grille d'occupation pour les acteurs (`111-v1-placement.md` §3), mais il
   peut tester les **objets** au moment du pas. Vérifie si `0071b508` (le pas)
   ou `0071bbb4` (le choix de direction) consultent autre chose que la
   cellule.

## Outils

```bash
python3 tools/cases.py --addr 0x71b508 --show
python3 tools/cases.py --addr 0x71bbb4 --show
python3 tools/cases.py --addr 0x65d4f0 --show --lines 80
python3 tools/resumes.py --query collision
python3 tools/correspondance.py --lookup 0x71b508
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas :
`-noanalysis` obligatoire, `-readOnly` sur `/home/yatomi/tmp/ghidra_proj_shop`,
et `DecompNew.java` **écrit** → copie jetable du projet (vérifie l'espace
`/tmp`, tmpfs de 7,5 Go).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/walkers.rs`,
`crates/reborn-app/src/loading/village.rs`,
`research/113-v1-collision.md`, `docs/progress/relais-v1-collision.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `market.rs`, `coin_price.rs`,
`companion.rs`, `crates/reborn-core/**`, `tools/**`.

⚠️ Le lot `suite-cablage` (autre agent) touche `loading/hud.rs`,
`intro.rs` et `village.rs` : garde ton diff **minimal** sur `village.rs`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
(le journal donne les cases et les déplacements des acteurs).
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + tests déterministes (un habitat sur le chemin bloque le pas ;
une case libre reste franchissable), note `research/113-v1-collision.md`,
fichier de progression. Une valeur sans source = pas de code + entrée
`UNKNOWNS`. Commits par responsabilité. **Ne pousse pas, ne fusionne pas** :
termine par le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check` et `git log --oneline main..HEAD`.

**Commande de lancement du jeu** (à recopier dans ta réponse finale, avec ce que le propriétaire doit voir) :

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
