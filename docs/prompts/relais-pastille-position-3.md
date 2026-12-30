# Consigne · lot `pastille-position-3` — la pastille est encore trop basse

Worktree `agent/pastille-position-3`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-pastille-position-2.md` et
`research/150-pastille-position-2.md` (le lot précédent, fusionné : il a chiffré
l'écart), puis `relais-pastille-position.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « **La bulle est toujours trop basse**, peut-être que **le point de pose de
> l'habitat est mal estimé aussi**. »

## Ce que le lot précédent a établi

- Position **obtenue** : `(x_proj, y_proj − 34)`.
- Position **attendue** par `0070d28c` : `(x_proj, y_proj − 34 + h·DAT×zoom)`,
  où `h = [objet+0x350]` est la **hauteur mesurée de l'étiquette de nom**.
- **Écart vertical seulement** (`fadd s1, s9, s0` ; `x` n'est jamais touché).
- Le signe de `h` n'est **pas prouvé** : si `h < 0`, le client est trop bas et
  la pastille doit monter.
- `DAT_019ac320 × UI+0x11e50` = échelle monde à l'écran (× 0,7 en boutique, × 1
  ailleurs, × zoom).

## La piste nouvelle du propriétaire : le point de pose de l'habitat

Si la pastille est **encore** trop basse après ce calcul, le point de référence
lui-même est peut-être faux. **`0073c1b0`** (le pivot du corps) projette
`+0x240/+0x244` — mais pour un **objet posé** (habitat), la position monde est
écrite par `0073c23c` sur `project(x + w, y + h)` (coin **bas**), alors qu'un
acteur prend `project(case) + (0, 24)`. **Vérifie laquelle des deux formules
s'applique à l'habitat** dans le client (`village.rs`, `screen(obj.world, …)`,
`prepare()`), et si l'écart entre les deux explique la différence restante.

Compare les deux points à l'écran pour la même case : `project(case)` vs
`project(case + (1,1))` — 24 px d'écart en `y`, exactement l'ordre de grandeur
qui manque.

## Ce qu'il faut livrer

1. **Le signe et la valeur de `h`** (ou, si `h = 0` sur le profil neuf, la
   preuve que le terme est nul — et alors le décalage vient d'ailleurs).
2. **Le bon point de pose** pour l'habitat (formule exacte du binaire).
3. Une **description chiffrée** dans ton relais : position attendue vs obtenue,
   en pixels et en direction — c'est ce qui te permet de conclure sans capture.

⚠️ Ne change pas le point des **acteurs** (Sid et Manny sont validés depuis
`v1-positions`) : si la formule corrigée touche `screen(obj.world, …)`, vérifie
que les acteurs gardent leur position (test).

## Outils

```bash
python3 tools/cases.py --addr 0x70d28c --show --lines 60
python3 tools/cases.py --addr 0x73c1b0 --show
python3 tools/cases.py --addr 0x73c23c --show
python3 tools/cases.py --addr 0x70bdd0 --show --lines 120
python3 tools/resumes.py --query habitat
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
Le désassemblage brut `llvm-objdump -d --start-address=… --stop-address=…` sur
`~/apks/iav_work/lib/arm64-v8a/libiceage.so` (Ghidra = ELF + 0x100000) est plus
sûr que le pseudo-code pour les flottants.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`,
`research/154-pastille-position-3.md`,
`docs/progress/relais-pastille-position-3.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `market.rs`, `coin_price.rs`,
`companion.rs`, `level_up.rs`, `quest.rs`, `walkers.rs`, `birds.rs`,
`crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
(la pastille apparaît quand la production est terminée).
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + test déterministe, note `research/154-pastille-position-3.md`,
fichier de progression. Commits par responsabilité. **Ne pousse pas, ne fusionne
pas** : termine par le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD` et la **commande de lancement du
jeu** recopiée en clair, avec ce que le propriétaire doit voir.
