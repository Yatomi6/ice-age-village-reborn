# Consigne · lot `v1-apercu` — l'habitat du paresseux apparaît dès le début

Worktree `agent/v1-apercu`. Tranche 1 ouverte. **Un seul point : une
régression à corriger.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-v1-superposition.md` et `research/118-v1-superposition.md`
(le lot qui a introduit la régression), puis
`docs/progress/relais-v1-batiments.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire

> « Il y a dès le début **l'habitat du paresseux**, alors qu'il ne le faut
> pas. »

## La cause est déjà connue — c'est le lot `v1-superposition`

Le commit **`1fe3dae`** (« Trier l'habitat avec les objets du village ») a
déplacé l'**aperçu** de l'habitat dans la liste triée des objets :

```rust
// crates/reborn-app/src/loading/village.rs, dans Projection::load
insert_sorted(&mut keys, &mut ordered, building.key, building);
```

Avant ce commit, l'aperçu était dans `extra` et n'était dessiné que pour les
étapes `Placement`, `HabitatDelay(_)`, `Animal`, `AnimalPanel`, `AnimalUpdate`,
`AnimalDelay(_)`, `Exhausted`. Désormais l'entrée est dans `ordered` et **elle
est dessinée à toutes les étapes**, donc dès le début du tutoriel.

## Ce qu'il faut faire

1. **Rendre la visibilité conditionnelle** : l'habitat (aperçu `00714304` /
   habitation arrivée `00709928`) ne doit être dessiné que dans les étapes où
   il existe dans l'original — les mêmes que la condition `extra` (ou la
   condition exacte du binaire, à vérifier).
2. **Ne pas casser** le tri : l'entrée doit rester dans `ordered` (c'est ce qui
   fait passer le marcheur devant/derrière elle), mais **ne pas être dessinée**
   hors des étapes concernées.
3. **Vérifier la condition par la source** : `00709928` / `00714304` sont-ils
   conditionnés par un drapeau (panneau ouvert, étape de tutoriel) ? Donne
   l'adresse et la condition plutôt qu'une liste d'étapes devinée.
4. **Test** : un test déterministe qui vérifie que l'aperçu n'est pas dessiné
   avant l'étape de pose (par exemple `Stage::Tools` / début).

⚠️ C'est **ta** régression : ne cherche pas ailleurs. Si la condition exacte
n'est pas trouvable, la condition `extra` existante est déjà sourcée par les
lots précédents — utilise-la.

## Outils

```bash
python3 tools/cases.py --addr 0x709928 --show
python3 tools/cases.py --addr 0x714304 --show
python3 tools/cases.py --called-by 0x709928
python3 tools/correspondance.py --lookup 0x709928
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`,
`research/134-v1-apercu.md`, `docs/progress/relais-v1-apercu.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `market.rs`, `coin_price.rs`,
`companion.rs`, `level_up.rs`, `walkers.rs`,
`crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + test déterministe, note `research/134-v1-apercu.md`, fichier de
progression. Commits par responsabilité. **Ne pousse pas, ne fusionne pas** :
termine par le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD` et la **commande de lancement du
jeu** avec ce que le propriétaire doit voir.
