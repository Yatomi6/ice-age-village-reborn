# Consigne · lot `h1-emplacement-3` — H1, troisième reprise, changer de méthode

Worktree `agent/h1-emplacement-3`. Tranche 1 ouverte. **Un seul écart : H1.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
[le digest H1](../evidence/H1-pose.md), puis les trois relais précédents :
`relais-pose-habitat.md`, `relais-h1-emplacement.md`,
`relais-h1-emplacement-2.md` (et `research/97`, `127`, `136`).

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Trois tentatives, trois valeurs refusées par le propriétaire

| Lot | Case proposée | Fondement |
|---|---|---|
| `pose-habitat` | `(8, 3)` | chaîne `004d68c0` → … → `0065d4f0` ×2 |
| `h1-emplacement` | `(10, 3)` | centre caméra `00497504` → `DAT_019ac348` = projection de `(49,49)` |
| `h1-emplacement-2` | `(8, 0)` | `00552ddc` écrase le centre à l'ouverture du panneau : cadrage `(-159,-370)` |

**La méthode « deviner la case de départ » a échoué trois fois.** Ne recommence
pas une quatrième variation du même raisonnement.

## Changer de méthode — pistes neuves

1. **Partir du dessin de la case proposée.** Dans l'original, la case du
   candidat est **affichée** avant la confirmation (contour, surbrillance,
   curseur). Quelle fonction la dessine, et **quelle valeur de case** elle lit ?
   C'est la seule preuve directe de « la case proposée », indépendante de la
   chaîne de recherche.
2. **Partir de la confirmation.** Au clic de validation, quelle valeur est
   écrite dans l'objet habitat (cellule) ? Remonte de cette écriture.
3. **Vérifier que le problème est bien la case** et pas **sa projection à
   l'écran** : `0065bfd0`/`0065c000` puis `0073c23c` projettent la case ; une
   erreur d'origine (grille `98×98`, `SIDE`, `GRID.cell(CENTER)`) déplace le
   dessin sans changer la case.
4. **Les parcelles ouvertes** : la case proposée tombe-t-elle sur la première
   case libre (`0x400` effacé) ? Sur un profil neuf, combien de parcelles sont
   ouvertes et où ? (`004c6014`, `004bba68`).
5. **Le doute sur l'ordre des panneaux** : le lot précédent affirme que
   l'habitat (`0x0d`) s'ouvre après la boutique (`0x13`) — vérifie-le, c'est le
   pivot des trois échecs.

## Si tu ne trouves pas

C'est un résultat acceptable : **n'écris pas une quatrième case au hasard**.
Livre la liste des pistes explorées, l'endroit exact où la preuve s'arrête, et
une entrée `UNKNOWNS` précise (fonction, champ, valeur attendue).

## Outils

```bash
python3 tools/cases.py --addr 0x4d68c0 --show
python3 tools/cases.py --addr 0x498d84 --show
python3 tools/cases.py --called-by 0x498d84
python3 tools/resumes.py --query emplacement
python3 tools/correspondance.py --lookup 0x4d68c0
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
⚠️ `/tmp` est un tmpfs de 7,5 Go : vérifie l'espace, supprime ta copie après.

## Fichiers que tu peux écrire

`crates/reborn-core/src/village.rs`, `crates/reborn-core/src/tutorial.rs`,
`crates/reborn-app/src/loading/village.rs` (minimal),
`research/139-h1-emplacement-3.md`,
`docs/progress/relais-h1-emplacement-3.md`.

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

Note `research/139-h1-emplacement-3.md`, fichier de progression. Commits par
responsabilité. **Ne pousse pas, ne fusionne pas** : termine par le **SHA
complet** (`git rev-parse HEAD`), le résultat de `./dev check`,
`git log --oneline main..HEAD` et la **commande de lancement du jeu** recopiée en
clair, avec ce que le propriétaire doit voir.

## Cible donnée par le propriétaire (critère de vérification)

> « Il est **en dessous à gauche de l'attraction de peinture murale**, **de
> l'autre côté du chemin**. »

Sur la carte du profil neuf (`~/tmp/reborn-p55.qVWSpREh/amz/start.data`) :

- l'attraction de peinture murale est **`fun_stonedrawingwall` en `(4, 3)`** ;
- le **chemin** est la ligne d'`env_road` en **`y = 6`** (`x = 0..7`), plus la
  colonne `x = 7` (`y = 3..6`).

La case attendue est donc **en dessous et à gauche de `(4, 3)`, de l'autre côté
du chemin**, c'est-à-dire au-delà de `y = 6` (grand `y` = bas de l'écran en
isométrique). **Sers-t'en comme critère** : toute valeur qui ne tombe pas dans
cette zone est fausse, même si la chaîne semble fidèle.

Dis dans ton relais la case exacte que tu retiens et **pourquoi elle tombe
dans cette zone**, avec la source.
