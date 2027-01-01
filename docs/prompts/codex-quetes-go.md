# Prompt Codex — boutons GO des quêtes, déclenchements, et affichage de la quête du tutoriel

Travaille en français. Lis `AGENTS.md`, `research/279-quetes-pnj.md`,
`docs/progress/codex-quetes-pnj.md` et
`crates/reborn-app/src/loading/quest.rs` (`go_to_available`, `GoTo`,
`Objective`, `TaskList::load`, `go_to_hit`, `go_to_habitat`,
`guides_first_family`, `refresh_counts`).

Dump des fonctions décompilées (hors dépôt) : `~/tmp/reborn-exports/all.txt`
(`python3 tools/cases.py --addr 0x… --show --lines 40`,
`python3 tools/resumes.py --query objectif` / `go to`). Binaire :
`~/apks/iav_work/lib/arm64-v8a/libiceage.so` (adresse Ghidra = ELF + `0x100000`).

## Le retour du propriétaire

> « Ajoute les boutons **GO** dans les quêtes quand il y en a, et fais en sorte
> que leurs **événements** se déclenchent bien. Et profites-en pour corriger
> l'**affichage de la quête du tutoriel**. »

## 1. Les boutons GO

Aujourd'hui, `go_to_available()` (dans `quest.rs`) ne l'accorde qu'à la
**première famille du tutoriel** : `quest == "Breeding1"`, `task.kind == 10`,
`task.f0 == 2`, `count < c`, et l'habitat existe. Tout le reste des quêtes n'a
**jamais** de bouton GO.

À décoder dans l'original :

- **quand** une tâche porte un bouton GO : selon le `kind` (10 = ?, 11 = pose,
  4 / 12 / 29 = objectifs de village, 18 = nourrissage, 19 = pièces…), le champ
  `f0`, l'entité (habitat, décoration, attraction, animal) et l'état courant
  (fait / en cours) ;
- **ce que fait le clic** : déplacement de la caméra sur la cible
  (`go_to_habitat`, `guide_polygon`…), ouverture du panneau de l'objet, ou
  sélection — la « commande de déplacement » de `006cddc0` (mode 2) /
  `006cd734` ;
- **l'événement déclenché** ensuite : la tâche se valide-t-elle au bon moment
  (pose, récolte, nourrissage, famille complète, achat…) — vérifier que chaque
  `kind` remonte son événement au journal (`on_village_objective`,
  `on_village_harvest`, `on_entity_event`, `on_placed`…) et que le compteur et
  la coche suivent.

Puis : implémenter le bouton GO **général** (pas seulement `Breeding1`) : il
apparaît sur les tâches qui en ont un, à la bonne place (fiche 19 de `19_008`),
avec l'image/`Picture` et le libellé de l'original ; le clic **déplace la
caméra sur la cible** (ou ouvre ce que l'original ouvre) et **déclenche
l'événement attendu** ; il disparaît quand la tâche est faite.

## 2. L'affichage de la quête du tutoriel

Corriger le rendu de la quête du tutoriel (P24 / P8) : tâches listées, textes
(`Task`, `go_to`), compteurs, coche, icônes, fond et ombres — comparer avec la
capture de l'original (hors dépôt, `/tmp/ref-quete-tuto*.png`, à défaut refaire
une capture depuis Waydroid).

## Ce qu'il faut livrer

1. Une **note** (`research/` numéro libre) : la règle du bouton GO (par `kind`,
  `f0`, entité, état), ce que fait le clic, les événements par type de tâche, et
  ce qui était faux dans l'affichage du tutoriel — adresses à l'appui.
2. L'**implémentation** du GO général + les événements + le rendu du tutoriel.
3. Des **tests déterministes** : une tâche de chaque type avec GO (présence /
  absence), le clic déplace la caméra et valide la tâche, la coche et le
  compteur suivent, GO disparaît après validation, l'affichage du tutoriel
  correspond à la mesure.
4. Deux **captures** : une quête hors tutoriel avec son bouton GO, et la quête
   du tutoriel corrigée.

## Capturer ton écran

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 REBORN_DEBUG_MENU=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

Le menu debug (`F1` → « Sauter le tuto ») met le village en jeu libre avec
plusieurs quêtes ouvertes. Voir `docs/progress/captures-ecran.md`.

## Règles

- **Aucune valeur inventée** : provenance pour chaque constante (adresse, table,
  clé `.LANG`, asset) ; sinon `UNKNOWNS.md`.
- Ne casse rien des lots validés (tutoriel et son saut, HUD, P19, menu,
  inventaire, déplacement, renommage, bébé/ami, éclosion, rachat sans doublon,
  œuf unique, extensions, bonus de décoration bleu, cinématiques, quêtes après
  le tutoriel).
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours de
  route, `./dev check` une fois à la fin, commits par responsabilité,
  **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD`, les `UNKNOWNS` ajoutées, la commande de
  lancement recopiée.
