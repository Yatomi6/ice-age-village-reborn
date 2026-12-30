# Consigne · lot `h1-emplacement-4` — H1, avec la zone enfin délimitée

Worktree `agent/h1-emplacement-4`. Tranche 1 ouverte. **Un seul écart : H1.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
[le digest H1](../evidence/H1-pose.md), puis les quatre relais précédents
(`relais-pose-habitat.md`, `relais-h1-emplacement.md`,
`relais-h1-emplacement-2.md`, `relais-h1-emplacement-3.md`) et
`research/139-h1-emplacement-3.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Ce que le propriétaire a précisé (essai du 30 décembre)

> « Si on regarde les chemins comme un **L**, alors l'habitat est **à sa
> gauche**. » Et plus tôt : « en dessous à gauche de l'attraction de peinture
> murale ».

Traduction en cases, avec la projection du binaire (`0065bfd0`/`0065c000` :
`écran X = 24(x − y)`, `écran Y = 12(x + y)`) :

| Repère | Case | Écran |
|---|---|---|
| Peinture murale `fun_stonedrawingwall` | `(4, 3)` | `(24, 84)` |
| Colonne du L (`x = 7`, `y = 3..6`) | | X de 96 à 24, Y de 120 à 156 |
| Ligne du L (`y = 6`, `x = 0..7`) | | X de −144 à 24, Y de 72 à 156 |

« À gauche du L » = **écran X plus petit** ; « en dessous de la peinture » =
**écran Y plus grand que 84**. Les cases de la première parcelle qui
satisfont les deux :

```
(4,4) → (0, 96)    (3,5) → (-48, 96)    (4,5) → (-24, 108)    (5,5) → (0, 120)
```

**Les trois valeurs essayées sont hors zone** — `(8,3)`, `(10,3)`, `(8,0)` ont
toutes un `x` élevé, donc un écran X à droite. Une proposition correcte doit
tomber dans la liste ci-dessus (ou démontrer que la projection de cette carte
n'est pas celle-là).

## Ce que le lot précédent a prouvé (à ne pas contredire)

- `0065d0d4` fait `masque | 0x606`, et `0x606` **contient `0x400`** : une case
  dont le bit `0x400` n'est pas effacé est refusée. La chaîne ne choisit que
  dans les **parcelles ouvertes** (`004bba68`, `7 × 7` en dur) ; sur `start.data`
  il y en a deux, `(0,0)` et `(7,0)`.
- Donc toute case rendue est dans `x ∈ [0,13]`, `y ∈ [0,6]` — **ce qui contient
  les quatre candidates ci-dessus**.
- L'ordre des panneaux est confirmé (`0x13` puis `0x0d`), la projection est
  juste, la confirmation écrit la même case que l'aperçu.

## La contradiction à résoudre

La chaîne rejouée donne aujourd'hui `(8, 0)` — hors zone. La zone attendue est
**dans la même parcelle** `(0,0)`. Trouve **ce qui, dans la chaîne, place la
case à droite au lieu de la gauche** : la **case de départ** (centre caméra)
est le seul paramètre libre ; vérifie aussi l'ordre des appels
(`004d5a1c`/`00498d84`, `004da8c4`, `00531dc4`, `0065d4f0`) et si le fantôme
n'est pas créé en `(x + largeur, y + hauteur)` de l'empreinte
(`0073c23c(objet, x, y)` puis `project(x + w, y + h)`).

**Comparaison utile** : projette la case rendue par la chaîne (`(8,0)`,
`(8,3)`, `(10,3)`) et une candidate de la liste ; la **différence** entre les
deux écrans doit t'orienter vers le paramètre fautif.

## Outils

```bash
python3 tools/cases.py --addr 0x498d84 --show
python3 tools/cases.py --addr 0x4d5a1c --show --lines 80
python3 tools/cases.py --addr 0x73c23c --show
python3 tools/resumes.py --query emplacement
python3 tools/correspondance.py --lookup 0x498d84
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
⚠️ `/tmp` est un tmpfs de 7,5 Go : vérifie l'espace, supprime ta copie après.

## Fichiers que tu peux écrire

`crates/reborn-core/src/village.rs`, `crates/reborn-core/src/tutorial.rs`,
`crates/reborn-app/src/loading/village.rs` (minimal),
`research/142-h1-emplacement-4.md`,
`docs/progress/relais-h1-emplacement-4.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `market.rs`, `coin_price.rs`,
`companion.rs`, `level_up.rs`, `walkers.rs`, `birds.rs`, `quest.rs`,
`crates/reborn-core/src/{quests,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
(le journal affiche `Contrôle P19 depuis [...] vers (x,y), sans achat`).
Pendant le travail : `cargo test --locked -p reborn-core <filtre>`.
**`./dev check` seulement à la fin.**

**La case finale doit être dans la liste des quatre candidates** (ou la source
doit démontrer que la projection de cette carte diffère). N'écris pas une
cinquième valeur au hasard : si la preuve manque, dis ce qui bloque et propose
`UNKNOWNS`. Note `research/142-h1-emplacement-4.md`, fichier de progression.
Commits par responsabilité. **Ne pousse pas, ne fusionne pas** : termine par le
**SHA complet** (`git rev-parse HEAD`), le résultat de `./dev check`,
`git log --oneline main..HEAD` et la **commande de lancement du jeu** recopiée en
clair, avec ce que le propriétaire doit voir.
