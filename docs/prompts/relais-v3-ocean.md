# Consigne · lot `v3-ocean` — V3, pas d'océan visible au zoom du tutoriel

Worktree `agent/v3-ocean`. Tranche 1 ouverte. **Un seul écart.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
[le digest V3](../evidence/V3-ocean.md) (commence par lui), puis
`research/90-ocean.md`, `research/91-couches.md`, `research/91-camera.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire

> « L'océan s'affiche un peu dans le tutoriel. »

## Ce qui est déjà établi (ne pas refaire)

- `ld_water` est une **entrée de carte** en `(16, −24)`, sprite **606**,
  animation 0 de `58_006` (jointure `start.data` + `21_001`).
- `FUN_0066545c` teste quatre noms exacts dont `ld_water` et pose le marqueur
  template `+0x141` ; le filtre `0073bc64` rend vrai en `0073bd34` quand le
  marqueur est non nul, puis le dessin poursuit en `0073be98`.
- Le zoom de P55 va de **1 à 2,2 en 1000 ms** autour de `(−56, 147)`
  (`004c51dc`–`004c51f4`, `006f46c4`, `00869888`, `00869948`, `008699fc`,
  `007367f0`) ; la projection applique le zoom et `UI+0x11e50`
  (`0073beac`–`0073c094`).
- Ordre des couches : la nappe animée de `58_006` passe **avant** les berges
  de `58_000`, elles-mêmes avant les arbres (`91-couches`).

## La question

Les sources **ne démontrent pas** qu'il faut supprimer ou masquer le sprite —
un retrait global ne serait pas sourcé. Ce qui manque, c'est **l'alignement
exact à l'écran des bornes projetées de `ld_water` pendant tout le zoom** :

1. Projette ses coins avec le zoom interpolé, `UI+0x11e50` et le banc de
   projection (`007367f0`), et compare à la position attendue — c'est un
   **calcul**, pas une capture.
2. Si l'écart vient de la **caméra de départ** (centre, échelle, bornes
   `UI+0x8c4..UI+0x8c8`) ou de la **table de carte du profil neuf**, dis-le :
   c'est probablement là que se corrige le défaut, pas dans le dessin de l'eau.
3. Sinon, établis la **condition de visibilité** qui, dans l'original, empêche
   cette entrée de sortir à cette étape.

**Pas de masquage global.** Si la preuve manque : pas de code, entrée
`UNKNOWNS` proposée, et tu avances sur le point 1 ou 2.

## Outils (avant Ghidra)

```bash
python3 tools/cases.py --addr 0x66545c --show
python3 tools/cases.py --addr 0x73be98 --show
python3 tools/cases.py --called-by 0x73bc64
python3 tools/resumes.py --query eau
python3 tools/correspondance.py --lookup 0x66545c
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`,
`crates/reborn-app/src/loading/walkers.rs`,
`research/110-v3-ocean.md`, `docs/progress/relais-v3-ocean.md`.

**Interdits** : `loading/hud.rs`, `market.rs`, `coin_price.rs`,
`companion.rs`, `intro.rs`, `crates/reborn-core/**`, `tools/**`.

⚠️ Le lot `v1-marche` (autre agent) touche aussi `village.rs` : garde ton diff
**minimal**, sur la caméra ou les couches seulement.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Note de calcul `research/110-v3-ocean.md` (bornes, zoom, écart chiffré),
correctif éventuel + test, fichier de progression (résultat, commandes, ce qui
reste non vérifié, inconnues proposées). Commits par responsabilité.
**Ne pousse pas, ne fusionne pas** : termine par le **SHA complet**
(`git rev-parse HEAD`), le résultat de `./dev check` et
`git log --oneline main..HEAD`.

**Commande de lancement du jeu** (à recopier dans ta réponse finale, avec ce que le propriétaire doit voir) :

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
