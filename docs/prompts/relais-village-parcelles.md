# Consigne · lot `village-parcelles` — toutes les cases se dessinent pareil

Worktree `agent/village-parcelles`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-village-zones.md` et `research/119-village-zones.md`
(le lot codex précédent : analyse seule, aucun code).

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire

> « Dans le vrai jeu, **les parcelles accessibles sont plus claires que celles
> inaccessibles**, et que celles **pas encore débloquées**. »

C'est l'indice qui manquait : il y a (au moins) **deux états visuels** du sol —
clair / sombre, plus l'état « pas encore débloqué ».

## Le point de départ dans notre code

```rust
// crates/reborn-app/src/loading/village.rs
const SNOW_FRAME: usize = 5;
…
let mut item = Item::new(Content::Frame(ground, SNOW_FRAME), pivot);   // ligne ~783
```

**La boucle du sol utilise la même frame `SNOW_FRAME` pour toutes les
positions** : aucune distinction n'est dessinée aujourd'hui. C'est tout le
travail du lot.

## Ce que dit déjà la recherche 119

- `0066338c` parcourt 14 lignes et la longueur effective de chacune ; l'entier
  lu dans le tableau du terrain (objet de `006443cc`, champ `+8`) **indexe la
  table `019afad0`**, et le résultat est la frame passée à `00662680` →
  `0078bf54`. **Cette frame dépend donc de la case** — c'est là que se joue la
  distinction.
- Le champ **`+e4`** des objets de parcelle vaut 0 avant l'insertion et passe à
  1 après l'appel virtuel `+50` pour la liste `00832a04` (déverrouillage),
  reste 0 pour `00832a34` (verrou). `004bba68` le fait aussi passer de 0 à 1
  pour les parcelles ouvertes du fichier initial. C'est un **indice d'état**.
- Un objet `land_lock` existe, mais « sa présence ne suffit pas à identifier une
  zone verrouillée ».

## Ce qu'il faut établir

1. **La table `019afad0`** : combien d'entrées, quelles frames, et quel est
   l'entier de terrain qui l'indexe. Lis la table du cache local et le tableau
   de terrain.
2. **Le lien `+e4` → frame** : est-ce ce champ qui choisit l'entrée de la table
   (état ouvert/verrouillé), ou deux objets distincts (un `land_lock` posé sur
   la parcelle) ?
3. **La teinte** : « plus claires » peut venir d'une frame différente **ou**
   d'une couleur/alpha différent appliqué au sprite. Cherche la couleur passée
   au lecteur de tuile (`00662680`/`0078bf54`).
4. **Le cas « pas encore débloqué »** : s'il est distinct de « inaccessible »,
   donne le troisième état.

## Outils

```bash
python3 tools/cases.py --addr 0x66338c --show --lines 80
python3 tools/cases.py --addr 0x662680 --show
python3 tools/cases.py --addr 0x4bb868 --show
python3 tools/resumes.py --query parcelle
python3 tools/correspondance.py --lookup 0x66338c
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
⚠️ `/tmp` est un tmpfs de 7,5 Go : vérifie l'espace, supprime ta copie après.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`,
`crates/reborn-core/src/village.rs`,
`research/122-village-parcelles.md`, `docs/progress/relais-village-parcelles.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `market.rs`, `coin_price.rs`,
`companion.rs`, `loading/walkers.rs`,
`crates/reborn-core/src/{tutorial,quests,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

⚠️ Le lot `v1-superposition` (autre agent) touche aussi `village.rs` : garde
ton diff **minimal**.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + tests déterministes (une case claire et une case sombre ne se
dessinent pas pareil), note `research/122-village-parcelles.md`, fichier de
progression. Une valeur sans source = pas de code + entrée `UNKNOWNS`.
Commits par responsabilité. **Ne pousse pas, ne fusionne pas** : termine par le
**SHA complet** (`git rev-parse HEAD`), le résultat de `./dev check`,
`git log --oneline main..HEAD` et la **commande de lancement du jeu** avec ce
que le propriétaire doit voir.
