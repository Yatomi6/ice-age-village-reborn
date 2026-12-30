# Consigne · lot `h1-emplacement-2` — H1, reprendre la recherche de la case

Worktree `agent/h1-emplacement-2`. Tranche 1 ouverte. **Un seul écart : H1.
Reprise complète.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
[le digest H1](../evidence/H1-pose.md), puis
`docs/progress/relais-h1-emplacement.md` et `research/127-h1-emplacement.md`
(le lot précédent), `research/97-pose-habitat.md`, `research/81-marche-placement.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire

> « Le changement de position n'est pas le bon, il faut recommencer à
> chercher. »

**Deux tentatives, deux échecs — ne t'appuie sur aucune des deux valeurs :**

| Attempt | Case proposée | Fondement |
|---|---|---|
| lot `pose-habitat` | `(8, 3)` | chaîne `004d68c0` → … → `0065d4f0` ×2 rejouée fidèlement |
| lot `h1-emplacement` | `(10, 3)` | centre caméra `00497504` lu dans `DAT_019ac348`, construit avec la projection de la case `(49, 49)` |

Le propriétaire a jugé **les deux** fausses. La seconde était un déplacement de
la case de départ (`(4,7)` → `(49,49)`), donc la chaîne de recherche est
peut-être hors de cause : ce qui reste à trouver, c'est **ce que l'original
propose réellement**.

## Reprends la question à zéro

1. **Ne réutilise pas la case de départ comme acquis.** Vérifie où le client
   injecte la position de départ (`GRID.cell(CENTER)`) et **ce que
   l'initialiseur statique de `DAT_019ac348`** y met réellement au lancement du
   tutoriel — c'est ce que le lot précédent a changé.
2. **Le chemin de l'aperçu** : quel appel pose la case montrée à l'écran avant
   la confirmation ? Examine `004c45d8` (sélection du fichier de carte),
   `004bba68` (lecture et filtre de création), `004d68c0` / `00498d84`
   (aperçu et confirmation), et vérifie l'**ordre** des appels.
3. **Les autres filtres** : U034 (le filtre de création de `004bba68` appliqué
   ou non, seuil 41/55/69/97), U035 (`004c6014`, `00832a04`/`00832a34`),
   `004ba74c` sur une sauvegarde neuve.
4. **Ce que la case dépendante de l'état** : le drapeau de déverrouillage de
   parcelle (`0x400`) — la proposition peut tomber sur la première case libre,
   qui dépend des parcelles ouvertes sur un profil neuf.
5. Si la preuve ne vient pas : **écris-le** (branche manquante, adresse non
   décompilée) et propose une entrée `UNKNOWNS`. Ne livre pas une valeur non
   prouvée.

## Outils

```bash
python3 tools/cases.py --addr 0x497504 --show
python3 tools/cases.py --addr 0x4c45d8 --show
python3 tools/cases.py --addr 0x4bba68 --show --lines 100
python3 tools/resumes.py --query emplacement
python3 tools/correspondance.py --lookup 0x497504
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
⚠️ `/tmp` est un tmpfs de 7,5 Go : vérifie l'espace, supprime ta copie après.

## Fichiers que tu peux écrire

`crates/reborn-core/src/village.rs`, `crates/reborn-core/src/tutorial.rs`,
`crates/reborn-app/src/loading/village.rs` (minimal),
`research/136-h1-emplacement-2.md`, `docs/progress/relais-h1-emplacement-2.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `market.rs`, `coin_price.rs`,
`companion.rs`, `level_up.rs`, `walkers.rs`,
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

**Ne change la case que si la preuve est solide** ; sinon laisse-la et explique
le chemin manquant. Note `research/136-h1-emplacement-2.md`, fichier de
progression. Commits par responsabilité. **Ne pousse pas, ne fusionne pas** :
termine par le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD` et la **commande de lancement du
jeu** recopiée en clair, avec ce que le propriétaire doit voir.
