# Consigne · lot `p6-croix` — croix de fermeture et contraste des textes de P6

Worktree `agent/p6-croix`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-compagnon-p6.md` (le lot précédent, fusionné : P1, P2, P3
sont livrés), puis `research/98-compagnon-p6.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « Je vois bien le temps, **juste la croix de l'interface n'est pas bien :
> elle ne rentre pas bien dans l'interface**, peut-être un problème de
> superposition. »

Deux points, et deux seulement :

1. **La croix de fermeture** ne rentre pas bien dans l'interface (superposition ?).
2. **Les textes du rendement et du temps restant** n'ont pas la bonne couleur ou
   la bonne police — en tout cas **trop peu de contraste avec le fond du
   panneau**. Le temps s'affiche désormais, mais il se lit mal.

Le reste de P6 est validé (vignette, valeurs, décompte vivant).

## Point de départ dans le code

`crates/reborn-app/src/loading/companion.rs` charge le sprite des contrôles :

```rust
let frames = [0, 3, 4, 7].map(|i| rows[i][6] as usize);
let controls = Sprite::load(cache, rows[3][5], &frames)?;   // group 19_006
```

et le dessine avec `Sprite::draw_flags`. Le facteur d'échelle vient de
`Sheet::factor` / `axis_shift` (voir `village.rs`), et la superposition dépend
de l'ordre de dessin.

## Point 2 — couleur et police des textes (rendement, temps restant)

Le code de ce lot écrit ces deux textes : regarde **la couleur passée à
`screen.paint`** et **la police utilisée**.

- Dans le binaire, la palette et la police viennent des tables de rendu : pour
  P19 le titre utilise déjà une couleur littérale
  (`[34/255, 150/255, 201/255]`, `06/001900` → `00601bb0`) ; pour P6, cherche
  l'équivalent — **couleur (palette 0 ou index) et police `0x520`**, comme le
  titre `005657e0`.
- Vérifie aussi le **calque** : les textes sont-ils dessinés *au-dessus* du fond
  du panneau (ordre de dessin) ou dessous ?
- Si la source ne donne pas la couleur, le disent : **pas de valeur inventée**,
  entrée `UNKNOWNS` et le texte reste tel quel.

## Point 1 — à établir par le binaire

1. **Quelle frame est la croix** parmi `[0, 3, 4, 7]`, et à quelle fiche elle
   correspond dans `19_006` (position `x`, `y`, taille `l`, `h`, parent).
2. **Son échelle** : le facteur de groupe (`006e1f58`, table des `/NN`) et le
   recentrage `axis_shift` (`00543434`) — la même erreur que le facteur `2,0`
   des marcheurs a été corrigée en `107-v1-taille.md`, vérifie qu'il n'y en a
   pas une ici.
3. **La superposition** : dans l'original, la croix passe-t-elle devant ou
   derrière le panneau (ordre de dessin, priorité) ? Notre client la dessine
   peut-être sous le fond.
4. **La zone cliquable** de la croix : correspond-elle à la zone dessinée ?

## Outils

```bash
python3 tools/cases.py --addr 0x5733a4 --show
python3 tools/resumes.py --query croix
python3 tools/cases.py --addr 0x543434 --show      # axis_shift
python3 tools/correspondance.py --lookup 0x5733a4
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/companion.rs`,
`crates/reborn-app/src/loading.rs`,
`research/117-p6-croix.md`, `docs/progress/relais-p6-croix.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `market.rs`, `coin_price.rs`,
`village.rs`, `walkers.rs`,
`crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`,
puis clique sur l'habitat du paresseux.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + tests déterministes (géométrie de la croix, ordre de dessin),
note `research/117-p6-croix.md`, fichier de progression. Une valeur sans
source = pas de code + entrée `UNKNOWNS`. Commits par responsabilité.
**Ne pousse pas, ne fusionne pas** : termine par le **SHA complet**
(`git rev-parse HEAD`), le résultat de `./dev check` et
`git log --oneline main..HEAD`.

**Commande de lancement du jeu** (à recopier dans ta réponse finale, avec ce que le propriétaire doit voir) :

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
