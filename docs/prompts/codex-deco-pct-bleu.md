# Prompt Codex — pourcentage de décoration : police et couleur (problème N)

Travaille en français. Lis `AGENTS.md`, le problème **N** de
`docs/progress/problemes-2027-01-01.md`, `research/265-bonus-decoration-fiche.md`
et `crates/reborn-app/src/loading/companion.rs` (`Panel::draw_other`, la ligne
`DECO_BONUS_ROW`).

Dump des fonctions décompilées (hors dépôt) : `~/tmp/reborn-exports/all.txt`
(`python3 tools/cases.py --addr 0x5f28ec --show --lines 60`). Binaire :
`~/apks/iav_work/lib/arm64-v8a/libiceage.so` (adresse Ghidra = ELF + `0x100000`).

## Le retour du propriétaire

> « La police de pourcentage dans l'interface des décorations n'est pas la
> bonne : elle apparaît **blanche** au lieu d'être **bleue**. »

Aujourd'hui, la ligne « BONUS +N% » de la fiche 11 de P7 est peinte par
`text_layer(...)` (donc **blanche**) avec `hud.labels` (police `0x51f`). Or la
capture de l'original (`/tmp/ref-deco-bonus.png`, hors dépôt) la montre
**bleue** — la teinte des fiches 9/10 de P7 et des libellés de P6
(`LABEL_TINT` = `[34/255, 150/255, 201/255]`, `text_layer_tinted`).

## Ce qu'il faut faire

1. **Vérifier la source** (`005f28ec`, branche `sVar4 == 2`) : la **couleur**
   (teinte exacte, piste : `text_layer_tinted` + `LABEL_TINT`, ou une autre
   constante du panneau) et la **police** exacte (index de police dans la
   table `19_007` / le widget, taille, style). Comparer avec les fiches 9 et
   10 de P7 qui, elles, sont déjà bleues.
2. **Corriger** le rendu : la ligne de bonus passe par le même chemin teinté
   que les libellés bleus, avec la bonne police et la bonne taille.
3. Vérifier que rien d'autre n'est concerné (la ligne existe-t-elle ailleurs
   dans P7 ? dans la fiche d'une décoration en boutique P19 ?).
4. **Tests** : la ligne est peinte avec la teinte attendue (compter / vérifier
   la couleur passée au rendu, ou le chemin `text_layer_tinted`) ; test
   existant `decoration_bonus_is_the_localized_percentage_line` conservé ;
   capture de la fiche P7 d'une décoration montrant la ligne bleue.

Si la source est ambiguë, note-le dans `UNKNOWNS.md` et prends la mesure de la
capture comme référence (« mesure ± n px »).

## Ce qu'il faut livrer

- une note courte (`research/` ou complément de `research/265`) : couleur et
  police relevées, adresses ;
- le correctif dans `companion.rs` (+ `hud.rs` si nécessaire) ;
- les tests et une **capture** de la fiche d'une décoration (écran virtuel).

## Capturer ton écran

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 REBORN_DEBUG_MENU=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

Le menu debug (`F1` → « Sauter le tuto ») met le village en jeu libre : cliquer
une décoration ouvre sa fiche P7. Voir `docs/progress/captures-ecran.md`.

## Règles

- **Aucune valeur inventée** : provenance pour chaque constante (adresse, table,
  clé `.LANG`, capture) ; sinon `UNKNOWNS.md`.
- Ne casse rien des lots validés (tutoriel et son saut, HUD, P19, menu,
  inventaire, déplacement, renommage, bébé/ami, éclosion, rachat sans doublon,
  œuf unique, extensions).
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours de
  route, `./dev check` une fois à la fin, commits par responsabilité,
  **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD`, les `UNKNOWNS` ajoutées, la commande de
  lancement recopiée.
