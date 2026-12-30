# Consigne · lot `pastille-position-6` — la pastille est **encore** trop basse

Worktree `agent/pastille-position-6`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-pastille-position-5.md` et `research/163-pastille-position-5.md`
(le lot précédent, fusionné : `h = −88`), puis `research/160-pastille-position-4.md`
(`h = −44`), `research/154-pastille-position-3.md` (`h = −22`) et
`research/150-pastille-position-2.md`.

## Le retour du propriétaire (essai du 30 décembre, après `aa0e38d`)

> « **ce n'est pas assez haut encore, il faut continuer les recherches** »

Quatre tours, quatre hauteurs de la même constante :
`−22` (154) → `−44` (160) → `−88` (163). **Il faut arrêter de monter `h` à
l'aveugle.** La note 163 montre déjà pourquoi : la mesure sur la capture de
l'original borne `|h|` entre **75 et 102**, et `−88` est **au milieu** de cette
plage. Si l'écran est toujours trop bas alors que la constante est déjà dans la
fourchette mesurée, c'est que **le modèle autour de `h` est faux**, pas `h`.

## État exact dans `main`

`crates/reborn-app/src/loading/village.rs` :

| Élément | Ligne | Valeur |
|---|---|---|
| `BADGE_LABEL_HEIGHT` | ~506 | `-88.` |
| `VALUE_METRIC_Y` | ~447 | `-40.` |
| `BADGE_ANIMATION` | ~380 | `0x2e` |
| `badge_pose` (aframe) | ~390 | `(0, −34)` |
| `badge_point` | ~524 | `pivot + offset + (0, label_height)` |
| appel en boutique | ~1689 | `badge_point(pivot, offset, BADGE_LABEL_HEIGHT * zoom)` |

## Les cinq angles à instruire (dans cet ordre)

### A — quel est le **point de référence** de la pastille ? (le plus prometteur)

Tout le raisonnement depuis 154 suppose que la pastille se pose au-dessus du
**pied de l'empreinte** de l'habitat. Or `0073c23c` pose la pastille sur le
**pivot** de l'habitat, et personne n'a établi que ce pivot est le pied de
l'empreinte pour les huit habitats.

La capture `screenshots/screenshot-2026-12-26_22-03-58-1-default.png` (hors
dépôt) porte **huit pastilles** (relevé §5.1 de la note 163). Refais le relevé
par masques de couleur et donne, **pour chacune des huit** :

- la distance verticale pastille → pied de l'empreinte (mesure actuelle) ;
- la distance verticale pastille → **sommet** de l'habitat ;
- la distance verticale pastille → **centre de la parcelle** (case 48 × 24).

**Si l'une des trois est constante et que les deux autres varient, c'est elle
le vrai ancrage** — et alors la constante `h` doit être remplacée par la
grandeur mesurée (fraction de la hauteur du sprite, ou diagonale de la case).
Une constante qui ne serait constante sur aucune des trois lignes invalide le
modèle entier : dis-le et propose la grandeur qui l'est.

Élargis aux **28 captures** de `screenshots/` (hors dépôt, jamais copiées ni
citées comme fichiers versionnés) : chaque habitat avec une pastille donne un
point de plus. Note la précision.

### B — le client dessine-t-il l'habitat au même endroit que l'original ?

Si l'habitat est peint **plus bas** (ou plus grand) dans le client, la pastille
est à la bonne place absolue et c'est l'habitat qui est faux. Prends une
capture **de notre client** (boutique ou village, décompte à « Prêt ») et mesure
sur les deux images : écart pastille ↔ pied de l'empreinte, écart pastille ↔
sommet. Un écart client / original de `N` px désigne le lot à corriger et
retire `N` de `h`. Vérifie aussi le facteur `zoom` de l'appel (ligne ~1689) :
`h` est multiplié par `DAT_019ac320 × UI+0x11e50` (`0070d28c`) dans
l'original ; contrôle que notre `zoom` est bien cette même grandeur, à
955 × 522 **et** à 1280 × 720. Si le facteur diffère, l'écart est
proportionnel au cadrage, pas constant — c'est un signe distinctif net.

### C — la pile non initialisée (`rect.y`)

`h = min(pile, −22, −62)` d'après la note 163 : le troisième candidat
(`sp + 0x64` de `0070bdd0`, ELF `60c39c`) n'a **aucun écrivain** visible.
Cherche si un chemin réel l'écrit (`llvm-objdump` sur toute la fonction
`70bdd0`, appels indirects, pile réutilisée par un appel précédent) ou si une
table de métriques de `1_003` donne une ligne `k > 1` plus profonde que `−40`
(le relevé de 163 ne donne que `k = 1`). Une valeur de pile de l'ordre de
`−120` expliquerait les quatre tours.

### D — le placement des modules de la pastille

`0078c64c` pose le quad à `origine + décalage_fmodule × échelle`. Vérifie que
le client applique **les deux** décalages pour la bulle **et** pour la pièce
(module 221 : `(−29, −30)` ; pièce : `(−18, −19)`, note 163 §3). Un décalage
oublié sur la pièce ou la bulle vaut déjà 30 px et se lit comme « trop bas ».

### E — le second étage : y a-t-il **deux** termes ?

`h` est présenté comme « la hauteur de l'étiquette de nom ». Rien n'établit
qu'un seul terme s'applique : `0070d28c` lit aussi le fondu `UI+0xacd` et
`DAT_019ac320`. Cherche un second décalage vertical constant (par exemple la
hauteur de ligne d'une **autre** police, ou une constante de table `21_0xx`
liée à l'habitat) qui s'ajouterait à `h`.

## Règles de la maison

On n'invente rien : chaque constante garde sa provenance (adresse Ghidra du
dump, table, asset, ou mesure de capture étiquetée « mesure, précision ± n px »).
Pas de valeur par défaut : si un paramètre ne peut pas être établi, liste
l'entrée `UNKNOWNS` dans ton relais (l'intégrateur l'ajoute). Les captures de
l'original restent **hors dépôt**.

## Outils

```bash
python3 tools/cases.py --addr 0x70bdd0 --show --lines 140
python3 tools/cases.py --addr 0x73c23c --show --lines 90
python3 tools/cases.py --addr 0x78c64c --show --lines 90
python3 tools/cases.py --addr 0x70d28c --show --lines 90
python3 tools/resumes.py --query pastille
/usr/bin/llvm-objdump -d --start-address=0x60bdd0 --stop-address=0x60c3d8 \
  ~/apks/iav_work/lib/arm64-v8a/libiceage.so
```

(Adresse Ghidra = vaddr ELF + `0x100000`.) Dump : `~/tmp/reborn-exports/all.txt`.
Ghidra : `-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/village.rs` ;
- un **nouveau** fichier `research/166-pastille-position-6.md` (165 est réservé
  au lot `b4-eau-animee-2`) ;
- `docs/progress/relais-pastille-position-6.md`.

**Interdits** : `crates/reborn-app/src/loading.rs`, les autres fichiers de
`crates/reborn-app/src/loading/*.rs`, `crates/reborn-core/**`,
`crates/reborn-render/**`, `crates/reborn-formats/**`, `crates/reborn-import/**`,
`tools/**`, `Cargo.toml` / `Cargo.lock`, `AGENTS.md`, `PROGRESS.md`,
`UNKNOWNS.md`, `docs/progress/board.md`, `docs/prompts/**`.

## Méthode et livrables

1. `cargo test --locked -p reborn-app loading::village` pendant le travail.
2. Si tu remplaces la constante par une grandeur mesurée, écris le test
   déterministe qui porte la mesure et sa précision.
3. Note `research/166-pastille-position-6.md` : ce que la mesure multi-habitats
   établit, ce qui était faux dans le modèle, la correction chiffrée, ce qui
   reste ouvert.
4. `docs/progress/relais-pastille-position-6.md` : réponse courte et chiffrée
   (obtenu / attendu, en pixels, avant / après).
5. **`./dev check` seulement à la fin** (doit finir par OK).
6. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine ta réponse par : le **SHA complet** (`git rev-parse HEAD`), le résultat
de `./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à
ajouter, et la commande de lancement recopiée en clair avec ce que le
propriétaire doit voir.
