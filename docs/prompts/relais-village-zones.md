# Consigne · lot `village-zones` — zones accessibles et zones verrouillées du village

Worktree `agent/village-zones`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`research/26-village-rules.md` (les bits de la grille) et
`research/91-couches.md` (ordre de dessin du terrain).

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## La demande du propriétaire

> « Corriger **la visibilité des zones accessibles du village** et **le visuel
> par rapport aux zones pas encore débloquées**. »

Autrement dit : à l'écran, on ne distingue pas ce qui est jouable de ce qui
ne l'est pas encore — et le rendu des zones verrouillées ne ressemble pas à
celui de l'original.

## Ce qui est déjà établi

- Chaque mot de la grille vaut `0x401` au départ ; `0x4c6014` enlève ou pose
  **`0x400`** (verrou de parcelle) par rectangles ; `0x65ce10` fait un OU du
  masque puis retire le bit vide ; `0x65ce74` efface des bits et remplace zéro
  par 1 ; `0x65ced4` et `0x65cf68` parcourent `[x, x+w[ × [y, y+h[`.
- Les bits de collision (voir `26-village-rules.md` § tableau) : `0x02`/`0x04`
  occupation au sol et en hauteur, `0x08` coin de clôture, `0x10/0x20/0x40/0x80`
  collision joueur/animal/objet/temporaire, `0x200` décor, `0x400` verrou.
- Dessin des tuiles : `00662680` dessine la tuile d'une case via `0078bf54`,
  `006630e0` dessine les tuiles visibles autour de la caméra, `0065c36c` /
  `0065c5dc` projettent les coins d'une tuile, `00662a3c` construit une chaîne
  de débogage des masques.
- Ordre et priorité des couches : `91-couches.md`.

## Les questions à trancher par le binaire

1. **Comment l'original distingue une zone verrouillée** : la tuile n'est pas
   dessinée ? dessinée avec une autre frame/teinte ? recouverte d'un voile ?
   Repliée d'une clôture (`0x08`) ? Cherche le lecteur du bit `0x400` dans le
   chemin de dessin, pas seulement dans les tests de pose.
2. **Ce que voit le joueur sur une parcelle non débloquée** vs une parcelle
   libre : frames, teintes, sprites de bordure (`env_*`), ordre.
3. **La zone accessible** : est-elle bornée par la caméra (`UI+0x8c4..0x8c8`,
   `004c78b4`), par la grille, ou par le terrain lui-même ? Une case hors carte
   (`0x6545c` / `006630e0`) se dessine-t-elle ?
4. Si un élément du décor marque la limite (« mur », « clôture », « neige »),
   donne son `name` de `21_001` et sa frame.

## Outils

```bash
python3 tools/cases.py --addr 0x662680 --show
python3 tools/cases.py --addr 0x6630e0 --show
python3 tools/resumes.py --query tuile
python3 tools/cases.py --find 0x400 --limit 12
python3 tools/correspondance.py --lookup 0x662680
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
⚠️ `/tmp` est un tmpfs de 7,5 Go : vérifie l'espace et supprime ta copie après.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`,
`crates/reborn-app/src/loading/walkers.rs`,
`crates/reborn-core/src/village.rs`,
`research/119-village-zones.md`, `docs/progress/relais-village-zones.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `market.rs`, `coin_price.rs`,
`companion.rs`,
`crates/reborn-core/src/{tutorial,quests,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

⚠️ Le lot `v1-superposition` (autre agent) touche aussi `village.rs` : garde
ton diff **minimal** sur ce fichier.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + tests déterministes (une case verrouillée et une case libre ne se
dessinent pas pareil), note `research/119-village-zones.md`, fichier de
progression. Une valeur sans source = pas de code + entrée `UNKNOWNS`.
Commits par responsabilité. **Ne pousse pas, ne fusionne pas** : termine par le
**SHA complet** (`git rev-parse HEAD`), le résultat de `./dev check` et
`git log --oneline main..HEAD`.

**Commande de lancement du jeu** (à recopier dans ta réponse finale, avec ce que le propriétaire doit voir) :

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
