# Consigne · lot `v1-taille` — V1, la taille des occupants du village

Worktree `agent/v1-taille`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
[le digest V1](../evidence/V1-marcheurs.md), puis
`docs/progress/relais-v1-marcheurs.md` (le lot précédent, fusionné) et
`research/106-v1-marcheurs.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire

> « Les deux entités sont bien là, **mais pas de la bonne taille** et elles ne
> marchent pas. »

Le lot `v1-marche` (autre agent, en parallèle) traite la marche. **Toi tu
traites la taille, et rien d'autre.**

## La question à trancher

Le binaire applique au marcheur, dans `0071c050` :

```c
FUN_008565e4(DAT_019ac320 * *(float *)(lru + 0x11e50) * 0.75, sprite)
```

Notre client applique `zoom × 0.75 × 2.0`, le **2.0** venant du profil du
groupe `/46` (`006e21f8`, table de flottants : `0x3faa3d71` = 1,33,
`0x40000000` = 2,0, `0x40200000` = 2,5). Si `DAT_019ac320` vaut 1, nos
marcheurs sont **deux fois trop grands**.

À établir par le binaire, pas par intuition :

1. **Ce que vaut `DAT_019ac320`** : c'est une globale en `.bss`, non lisible
   statiquement — cherche qui l'écrit dans le dump
   (`cases.py --find` sur son adresse ou `--str` sur le symbole), ou à défaut
   dis-le et propose une entrée `UNKNOWNS`.
2. **Ce à quoi sert le facteur 2,0 de `006e21f8`** : échelle de dessin, ou
   seulement chargeur de sprite ? Compare avec un objet normal du village
   (les autres passent par `004c78b8` et `scale: 0.5` dans `village.rs`).
3. **Le 0,75 de `0071c050`** : vérifie qu'il n'est pas déjà inclus dans le
   facteur de la feuille.

## Outils

```bash
python3 tools/cases.py --addr 0x71c050 --show --lines 45
python3 tools/cases.py --addr 0x6e21f8 --show --lines 90
python3 tools/correspondance.py --lookup 0x71c050
python3 tools/resumes.py --query échelle
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement si le dump ne répond
pas — voir les deux commandes exactes dans `AGENTS.md` (`-noanalysis`
obligatoire, `-readOnly` sur `/home/yatomi/tmp/ghidra_proj_shop`,
`DecompNew.java` exige une copie jetable).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/walkers.rs`,
`crates/reborn-app/src/loading/village.rs`,
`research/107-v1-taille.md`, `docs/progress/relais-v1-taille.md`.

**Interdits** : `loading/hud.rs`, `market.rs`, `coin_price.rs`,
`companion.rs`, `intro.rs`, `crates/reborn-core/**`, `tools/**`.

⚠️ L'autre lot (`agent/v1-marche`) touche aussi `walkers.rs` et
`village.rs` : garde ton diff **minimal** (l'échelle seule), pour que
l'intégration des deux reste triviale.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif d'échelle + test, note `research/107-v1-taille.md`, fichier de
progression (résultat, commandes, ce qui reste non vérifié, inconnues
proposées). Commits par responsabilité. **Ne pousse pas, ne fusionne pas** :
termine par le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check` et `git log --oneline main..HEAD`.

**Commande de lancement du jeu** (à recopier dans ta réponse finale, avec ce que le propriétaire doit voir) :

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
