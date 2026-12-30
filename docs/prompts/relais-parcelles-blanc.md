# Consigne · lot `parcelles-blanc` — le blanc des zones accessibles

Worktree `agent/parcelles-blanc`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-village-parcelles.md`, `research/122-village-parcelles.md`
et `research/119-village-zones.md` (les deux lots codex précédents : analyse
seule, **aucun code** — c'est pour ça que rien n'a bougé à l'écran).

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire

> « Rien n'a changé, et là actuellement **tout est comme si inaccessible**.
> **On voit la couleur qu'il faudrait pour les zones accessibles : c'est le
> même blanc qu'il y a autour de l'asset du chemin.** »

C'est l'indice décisif : la teinte « accessible » est **le blanc qui entoure le
sprite du chemin** — autrement dit, la zone accessible se dessine avec la même
matière/teinte claire que la bordure du chemin, et le reste (inaccessible, non
débloqué) en plus sombre.

## Le point de départ dans le code

`crates/reborn-app/src/loading/village.rs` dessine **toutes** les cases avec la
même frame (`SNOW_FRAME = 5`, ligne ~783). Les deux lots codex n'ont rien
changé : `research/122` dit seulement que la résolution des frames passe par
`amz/tile.data` (format 11 × 11, remise à zéro ARM64) et que « la neige reste
uniforme ».

## Ce qu'il faut établir

1. **La matière de la zone accessible** : ce blanc autour du chemin — est-ce
   une frame de `tile.data` (asset terrain), la teinte d'un sprite de bordure
   (`env_road` ?), ou une couleur unie appliquée au sol ? Donne l'asset, la
   frame, la couleur RGBA si c'est une couleur.
2. **Ce qui la distingue** : l'état de la case (bit `0x400`, champ `+e4` de
   l'objet parcelle, `0065ce10`/`0065ce74`), ou la présence d'un objet.
3. **Le cas « pas encore débloqué »** vs « inaccessible » : même teinte ou
   non ?
4. **Implémente** la distinction dans la boucle du sol, avec un test
   déterministe (deux états → deux rendus différents).

Si la source ne donne pas la teinte, ne l'invente pas : entrée `UNKNOWNS` et
dis-le. Mais l'indice du propriétaire (le blanc du chemin) doit permettre de
trancher.

## Outils

```bash
python3 tools/cases.py --addr 0x66338c --show --lines 80
python3 tools/cases.py --addr 0x662680 --show
python3 tools/resumes.py --query tuile
python3 tools/cases.py --find 0x400 --limit 12
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
⚠️ `/tmp` est un tmpfs de 7,5 Go : vérifie l'espace, supprime ta copie après.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`,
`crates/reborn-core/src/village.rs`,
`research/126-parcelles-blanc.md`, `docs/progress/relais-parcelles-blanc.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `market.rs`, `coin_price.rs`,
`companion.rs`, `level_up.rs`, `walkers.rs`,
`crates/reborn-core/src/{tutorial,quests,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

⚠️ Le lot `v1-positions` (autre agent) touche aussi `village.rs` : garde ton
diff **minimal** sur ce fichier.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

**Il faut du code visible cette fois** : si tu ne peux pas, dis explicitement
la question bloquante et propose l'entrée `UNKNOWNS` — ne livre pas une note
seule.

Correctif + tests, note `research/126-parcelles-blanc.md`, fichier de
progression. Commits par responsabilité. **Ne pousse pas, ne fusionne pas** :
termine par le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD` et la **commande de lancement du
jeu** avec ce que le propriétaire doit voir.
