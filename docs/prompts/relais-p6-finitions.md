# Consigne · lot `p6-finitions` — les icônes de P6 sont bleues, la croix à finir

Worktree `agent/p6-finitions`. Tranche 1 ouverte. **Deux points, dans P6.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-p6-croix.md` et `research/117-p6-croix.md` (le lot
précédent, fusionné : croix descendue sous le fond, textes 15/16 en palette 1).

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « La croix est mieux mais pas encore parfaite. Pour la lisibilité du texte,
> c'est bon, mais **les images à côté de la pièce d'or et de l'horloge sont
> aussi en bleu**, ce qui ne va pas. »

## Point 1 — les icônes en bleu (le plus net)

Dans `crates/reborn-app/src/loading/companion.rs`, `icon_text` dessine
**l'icône et le texte avec la même teinte** :

```rust
for (delta, tint, alpha) in [(1., [0.; 3], 85. / 255.), (0., color, 1.)] { … }
```

`color` est `LABEL_TINT` (le bleu de la fiche). L'icône 182 (`24_000`) et
l'icône 183 (`MessageContextButtonTimer`) sont donc teintées en bleu.

À établir par le binaire : **la teinte appliquée à l'icône du gabarit**
`0059f608` (`016607c6`, `\[182]+%s`) et à celle de `MessageContextButtonTimer`
(`\[183]%s`). La palette est souvent **0** (couleur d'origine du sprite) là où
le texte est en palette 1 — mais **vérifie**, ne suppose pas : lis la table de
la fiche et la couleur passée au lecteur, comme le lot `p6-croix` l'a fait pour
le texte.

Si l'icône doit garder ses couleurs d'origine, la correction consiste à
dessiner l'icône avec `[1.; 3]` (ou la palette sourcée) et à ne teinter que le
texte.

## Point 2 — la croix « pas encore parfaite »

Le lot précédent l'a descendue sous le fond (`Spr Draw` / ordre de dessin).
Reste à établir : **sa géométrie exacte** — position `x`, `y`, taille `l × h`,
parent (fiche de `19_006`), échelle et recentrage (`axis_shift`, `00543434`),
et la **zone cliquable** correspondante. Compare avec ce que le binaire
applique, comme pour le facteur `2,0` des marcheurs (`research/107-v1-taille.md`).

Si le retour reste vague, décris précisément **l'écart mesuré** (fiche, taille
attendue vs taille dessinée) pour que le propriétaire puisse juger.

## Outils

```bash
python3 tools/cases.py --addr 0x59f608 --show
python3 tools/resumes.py --query palette
python3 tools/cases.py --addr 0x543434 --show
python3 tools/correspondance.py --lookup 0x59f608
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
⚠️ `/tmp` est un tmpfs de 7,5 Go : vérifie l'espace, supprime ta copie après.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/companion.rs`,
`crates/reborn-app/src/loading.rs`,
`research/120-p6-finitions.md`, `docs/progress/relais-p6-finitions.md`.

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

Correctif + tests déterministes, note `research/120-p6-finitions.md`, fichier de
progression. Une valeur sans source = pas de code + entrée `UNKNOWNS`.
Commits par responsabilité. **Ne pousse pas, ne fusionne pas** : termine par le
**SHA complet** (`git rev-parse HEAD`), le résultat de `./dev check` et
`git log --oneline main..HEAD`.

**Commande de lancement du jeu** (à recopier dans ta réponse finale, avec ce que le propriétaire doit voir) :

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
