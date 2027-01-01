# Prompt Codex — le monde des dinosaures (Dino World)

Travaille en français. Lis `AGENTS.md`, `research/28-mini-jeux-dino.md` (§1, §5),
`crates/reborn-core/src/minigames.rs` (`DinoWorldProgress`,
`DinoWorldAvailability`, `dino_world_access` / `dino_world_free_unlock`),
`crates/reborn-app/src/loading/menu.rs` (entrée `DinoWorld`) et
`crates/reborn-formats/src/collections.rs` (`list_a`, drapeaux de monde).

Dump des fonctions décompilées (hors dépôt) : `~/tmp/reborn-exports/all.txt`
(`python3 tools/cases.py --addr 0x… --show --lines 40`,
`python3 tools/resumes.py --query dino`). Binaire :
`~/apks/iav_work/lib/arm64-v8a/libiceage.so` (adresse Ghidra = ELF + `0x100000`).

## La demande du propriétaire

> « Implémente le monde des dinosaures. Ce sont globalement les mêmes
> mécaniques que le monde normal. »

## Ce que l'on sait déjà (à confirmer et compléter)

- **Dino World = un second village (jungle)**, débloqué au **niveau 25**
  (`21_018` `DINO_WORLD`), puis `DINO_WORLD_UNLOCK` au **35** (voir
  `research/28` §1, §5) ; `minigames.rs` porte déjà `DinoWorldProgress` et
  `DinoWorldAvailability` (niveau, drapeau `unlocked`) ;
- textes : `Dialog_DinoWorldUnlockPrompt`, `Dialog_DinoWorldDialog0/1/1a/2`,
  `Dialog_BuckIce_Level21..34` (Buck, le visiteur de Dino World), et l'aide
  `MainHelp_Gameplay_…` existante ;
- les tables `21_001` / `21_002` marquent les éléments **par monde**
  (`list_a` : `[1]` = monde des dinosaures) : 12 des 36 animaux d'événement
  n'existent qu'à Dino World, deux habitats (`hab_dino_up25circus`,
  `hab_ice_up25circus`) n'existent pas encore dans nos tables ;
- la sauvegarde : le profil porte **deux villages** (cf. `IceAgeMap` /
  drapeaux de monde `ice_world`, `dino_world`) — à vérifier.

## Ce qu'il faut établir (sources Ghidra)

1. **Le basculement** : comment on va d'un monde à l'autre (bouton / menu /
   carte ?), la transition (décor, animation, temps de chargement), et ce qui
   est **commun** aux deux villages (HUD, porte-monnaie, niveau, XP, quêtes)
   contre ce qui est **par village** (objets posés, animaux, décorations,
   productions, inventaire, nids).
2. **L'état** : où sont stockées les deux grilles/parcelles, les extensions, le
   sol, les emplacements ; ce que le fichier de sauvegarde porte déjà pour
   Dino World et ce qu'il faut écrire/relire.
3. **Le catalogue** : ce que la boutique (P19) montre dans chaque monde
   (`list_a`), et ce qui change (décorations, habitats, animaux, prix).
4. **Les déclencheurs** : le déblocage au niveau 25, le prompt
   `Dialog_DinoWorldUnlockPrompt`, les dialogues de Buck
   (`Dialog_BuckIce_Level21..34`), l'entrée dans le monde, et les quêtes
   propres à Dino World (voir le prompt `codex-quetes-pnj.md` pour les PNJ).
5. **Les parallaxes / le sol / les fonds** du monde jungle (`30_xxx`, `28_xxx`
   du cache), et le décor de village (les 762 placements de `start.data` sont
   ceux du monde de glace : existe-t-il un `start` équivalent pour Dino
   World ?).

## Ce qu'il faut faire

- Décoder les points ci-dessus, puis **implémenter le Dino World en réutilisant
  les mécaniques du village normal** (même scène, même HUD, mêmes panneaux,
  mêmes règles de pose / récolte / élevage / boutique) avec un **état par
  monde** : `Village` / `Projection` séparés ou indexés par monde, catalogue
  filtré par `list_a`, sauvegarde des deux.
- Le déblocage au niveau 25 doit ouvrir le monde (prompt puis entrée) ; y
  entrer doit être possible sans quitter le client, revenir au monde de glace
  aussi, avec un état conservé pour chacun.
- Les quêtes, PNJ et dialogues du monde (Buck) doivent s'y déclencher comme
  dans le monde de glace.
- Si un élément n'est pas décodable (par ex. un `start.data` absent pour la
  jungle), **ne pas l'inventer** : le noter dans `UNKNOWNS.md` et livrer ce qui
  l'est (basculement, catalogue, déblocage, état sauvegardé).

## Ce qu'il faut livrer

1. Une **note** (`research/` numéro libre) : basculement, état, catalogue,
   déclencheurs, limites — adresses à l'appui.
2. L'**implémentation** (menu + scène + état + catalogue + sauvegarde).
3. Des **tests** : déblocage au niveau 25, `availability()` ; bascule de monde
   et retour ; catalogue filtré par `list_a` (un animal Dino absent du monde de
   glace et inversement) ; état par monde conservé ; sauvegarde relue ; les
   choses validées du monde de glace ne changent pas.
4. Une **capture** du monde des dinosaures.

## Capturer ton écran

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 REBORN_DEBUG_MENU=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

Le menu debug (`F1`) a un champ **Niveau** (`+1`, `XP plein`) pour atteindre le
niveau 25. Voir `docs/progress/captures-ecran.md`.

## Règles

- **Aucune valeur inventée** : provenance pour chaque constante (adresse, table,
  clé `.LANG`, asset) ; sinon `UNKNOWNS.md`.
- Ne casse rien des lots validés (tutoriel et son saut, HUD, P19, menu,
  inventaire, déplacement, renommage, bébé/ami, éclosion, rachat sans doublon,
  œuf unique, extensions, bonus de décoration bleu, second dialogue du
  niveau 2).
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours de
  route, `./dev check` une fois à la fin, commits par responsabilité,
  **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD`, les `UNKNOWNS` ajoutées, la commande de
  lancement recopiée.
