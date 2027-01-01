# Prompt Codex — Dino World, suite et fin (U091–U094)

Travaille en français, dans la même branche et le même worktree que le lot
`codex-dino-world` (`../ice-age-village-reborn-agents/codex-dino-world`).
Le lot précédent est déjà fusionné dans `main` : commence par
`git merge main` dans ce worktree pour repartir de l'état courant.
Lis `AGENTS.md`, `research/277-dino-world.md` (ce que le premier lot a établi et
ses limites) et `UNKNOWNS.md` **U091–U094**.

Dump des fonctions décompilées (hors dépôt) : `~/tmp/reborn-exports/all.txt`
(`python3 tools/cases.py --addr 0x… --show --lines 40`,
`python3 tools/resumes.py --query dino`). Binaire :
`~/apks/iav_work/lib/arm64-v8a/libiceage.so` (adresse Ghidra = ELF + `0x100000`).
Tables et cache privés : `/var/tmp/reborn-p55.qVWSpREh` (dont
`amz/start_dino.data`), packs CDN dans `~/iav-cache-cdn/`.

## Où en est le lot

Le premier lot a livré :
- le **catalogue filtré par `list_a`** (`market_catalog_for_world`,
  `initial_animals_for_world`) ;
- les **parcelles `IceAgeDinoMap`** lues/écrites par monde dans le profil.

Il a laissé **quatre inconnues**, qui sont tout le reste du monde des
dinosaures :

| # | Ce qui manque |
|---|---|
| **U091** | **bascule et transition** : `008184a0` construit `MessageToDinoWorld` / `MessageToIceWorld` (titre `MainHelp_Gameplay_DinoWorld_Title`, `MainItem_World`) ; `004d0e30` dépose le résultat 8/9 selon `UI+0x11fe8`. Le chemin qui consomme ce résultat, charge l'autre carte et fait la transition n'est pas suivi. Aucun contrôle de bascule dans le client. |
| **U092** | **sauvegarde par monde** : `004bb05c` lit `IceAgeMap` ou `IceAgeDinoMap` ; `00531878` sérialise `_gameMap3` ou `_dinoMap` ; `004b5114` restaure. Format Dino et répartition profil-commun / monde-local (monnaies, XP, quêtes, inventaire, productions, nids) non confirmés par un échantillon. |
| **U093** | **scène et environnement** : `amz/start_dino.data` existe dans le cache (869 placements, 4 parcelles) mais `Projection::load` ne lit que `start.data` ; sol, parallaxe, fond jungle non reliés aux `28_*` / `30_*`. |
| **U094** | **prompts, Buck, quêtes** : `00620ddc` ouvre le prompt au-delà du niveau 24, `00534130` contient `MessageDino_TooLowLevel`, callback positif `LAB_00525008`, gardes « une seule fois », ordre des `Dialog_BuckIce_Level%i`, quêtes de visite/retour. |

Déblocage connu : `21_018` `DINO_WORLD` = **niveau 25**, `DINO_WORLD_UNLOCK` =
**35** (gratuit) ; `DinoWorldProgress::availability()` gère déjà la distinction
(accès anticipé à 25, gratuit à 35).

## L'objectif : le monde des dinosaures jouable de bout en bout

Le propriétaire veut **la suite complète** : on doit pouvoir, dans le client :

1. **débloquer** Dino World au niveau 25 (prompt `Dialog_DinoWorldUnlockPrompt`
   + dialogues de Buck si la source les lie), payer l'accès anticipé si la
   source le prévoit, avec les gardes « une seule fois » ;
2. **basculer** entre le monde de glace et Dino World (contrôle de choix,
   transition, chargement de `start_dino.data`) — **U091** ;
3. **jouer** dans Dino World avec les **mêmes mécaniques** que le village
   normal : même scène, même HUD, mêmes panneaux (P19, P6, P30, P7, P0…), mêmes
   règles de pose / récolte / élevage / boutique, avec **un état par monde**
   (objets, animaux, décorations, productions, inventaire, nids) et le catalogue
   filtré par `list_a` — **U093** (scène) + le reste ;
4. **sauvegarder / relire** les deux mondes — **U092** ;
5. **quêtes et PNJ** de Dino World (Buck, `Dialog_DinoWorldDialog0/1/1a/2`,
   `Dialog_BuckIce_Level21..34`, `MessageDino_TooLowLevel`, quêtes de visite et
   de retour) — **U094** ;
6. **revenir** au monde de glace sans rien perdre.

## Méthode

- Décoder **chaque** inconnue dans l'ordre : **U093** (scène) → **U091**
  (bascule) → **U092** (sauvegarde) → **U094** (prompts/quêtes).
- Pour la scène, comparer au monde de glace : le chargement de `start.data`
  (`Projection::load`), les tables de sol (`019afad0`), les parallaxes et fonds
  ; le **même** code doit servir les deux mondes, paramétré par le monde.
- Pour la bascule, suivre `008184a0` → résultat 8/9 → le dispatch qui charge
  l'autre carte ; reproduire le panneau de choix (`MainItem_World`) et la
  transition.
- Pour la sauvegarde, s'appuyer sur un **profil d'échantillon** si possible
  (le propriétaire peut en fournir un avec les deux cartes) ; sinon lire le
  flux d'écriture et noter la part non prouvée.
- Ce qui n'est **pas** décodable ne s'invente pas : `UNKNOWNS.md`, et on livre
  le reste. **Aucune interface provisoire présentée comme le jeu.**

## Ce qu'il faut livrer

1. Une **note** (`research/` ou complément de `277`) : ce qui est établi pour
   U091–U094, avec adresses, et ce qui reste.
2. L'**implémentation** : scène Dino, bascule, état par monde, sauvegarde,
   prompts/quêtes/PNJ de Dino World, retour au monde de glace.
3. Des **tests** : déblocage à 25 et 35 ; bascule aller-retour ; catalogue
   filtré par `list_a` dans chaque monde ; état par monde conservé ; sauvegarde
   relue (deux cartes) ; quêtes/PNJ Dino déclenchés ; **les tests du monde de
   glace restent verts**.
4. Une **capture** du monde des dinosaures (village jungle, HUD, catalogue Dino)
   et du panneau de choix de monde.

## Capturer ton écran

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 REBORN_DEBUG_MENU=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

Le menu debug (`F1`, champ **Niveau**) permet d'atteindre le niveau 25. Voir
`docs/progress/captures-ecran.md`.

## Règles

- **Aucune valeur inventée** : provenance pour chaque constante (adresse, table,
  clé `.LANG`, asset) ; sinon `UNKNOWNS.md`.
- Ne casse rien des lots validés (tutoriel et son saut, HUD, P19, menu,
  inventaire, déplacement, renommage, bébé/ami, éclosion, rachat sans doublon,
  œuf unique, extensions, bonus de décoration bleu, cinématiques).
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours de
  route, `./dev check` une fois à la fin, commits par responsabilité,
  **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD`, les `UNKNOWNS` mises à jour (U091–U094),
  et la commande de lancement recopiée.
