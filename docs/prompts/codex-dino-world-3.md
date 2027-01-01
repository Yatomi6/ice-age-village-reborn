# Prompt Codex — Dino World : **implémenter**, pas documenter (U091–U094)

Travaille en français, dans le worktree `../ice-age-village-reborn-agents/codex-dino-world`
(branche `agent/codex-dino-world`). Commence par `git merge main`.

Lis `AGENTS.md`, `research/277-dino-world.md` et `UNKNOWNS.md` **U091–U094**.

## Consigne ferme

**Tu t'es arrêté trois fois sur de la documentation** (commits `dfb63f7`,
`0442aa6`, `54f4104` : commentaires, notes, `PROGRESS.md`, `UNKNOWNS.md`) alors
que la consigne demandait **le monde des dinosaures jouable**. Ce n'est pas
acceptable : **ne t'arrête pas sans résultat de jeu**.

- **Interdit** de terminer sur un lot qui ne modifie que `*.md` / des
  commentaires. Si ton dernier commit ne touche pas `crates/` en profondeur
  (scène, bascule, état, sauvegarde, dialogues), **ce n'est pas fini**.
- Les inconnues U091–U094 ne sont **pas** une raison de s'arrêter : chacune a
  déjà des pistes sourcées dans l'`UNKNOWNS.md` (fonctions et états cités).
  Tu vas **jusqu'au bout de chacune** : lire la fonction, désassembler si la
  décompilation échoue (`llvm-objdump -d`, adresses ELF = Ghidra − `0x100000`),
  décider, **coder**, **tester**.
- Si une sous-partie reste bloquée (ex. la vidéo publicitaire, un serveur), tu
  l'écris dans `UNKNOWNS.md` **et tu livres tout le reste**.

## Ce qui doit exister à la fin (livrable vérifiable)

1. **U093 — la scène Dino** : `Projection::load` (ou équivalent) charge
   `amz/start_dino.data` quand le monde courant est Dino ; le sol, la parallaxe
   et le fond jungle sont peints (voir `004bd030` cité dans l'`UNKNOWNS`) ; on
   **voit** le village jungle avec son HUD et son catalogue (`list_a`).
2. **U091 — la bascule** : un contrôle dans le client (menu ou bouton) permet
   de passer de la glace à Dino World et retour ; le panneau de choix
   (`MessageToDinoWorld` / `MessageToIceWorld`, `MainItem_World`) et sa
   transition sont reproduits d'après `008184a0` / `00495fd0`.
3. **U092 — la sauvegarde par monde** : les deux cartes sont écrites/relues
   (`IceAgeMap` / `IceAgeDinoMap`, `_gameMap3` / `_dinoMap`) ; un état de chaque
   monde survit à un rechargement.
4. **U094 — prompts, Buck, quêtes** : `Dialog_DinoWorldUnlockPrompt` au-delà du
   niveau 24 (`00620ddc`), les `Dialog_BuckIce_Level%i`, `MessageDino_TooLowLevel`
   et le déblocage au niveau 25 (`21_018` `DINO_WORLD`, gratuit à 35) sont
   déclenchés au bon moment.
5. **Un état par monde** : objets, animaux, décorations, productions,
   inventaire, nids — commun pour le HUD / porte-monnaie / niveau / XP.
6. **Des tests déterministes** couvrant les points 1 à 5, et **les tests du
   monde de glace toujours verts**.
7. **Des captures** : le village jungle (HUD + catalogue Dino) et le panneau de
   choix de monde, sur écran virtuel (hors dépôt).

## Méthode imposée

- Ordre : **U093** (scène) → **U091** (bascule) → **U092** (sauvegarde) →
  **U094** (prompts/quêtes).
- Pour chaque inconnue : lire l'`UNKNOWNS` (fonctions citées), ouvrir le
  désassemblage, poser la règle, **coder**, **tester**, committer. Un commit par
  étape, avec le résultat visible.
- Lance le jeu sur l'écran virtuel pour **voir** la scène Dino avant de dire
  qu'elle marche :

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"
REBORN_P55_LANG=1 REBORN_DEBUG_MENU=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

- Le menu debug (`F1`, champ **Niveau**) permet d'atteindre le niveau 25.

## Règles

- **Aucune valeur inventée** : provenance pour chaque constante (adresse, table,
  clé `.LANG`, asset, mesure) ; sinon `UNKNOWNS.md`.
- Ne casse rien des lots validés (tutoriel et son saut, HUD, P19, menu,
  inventaire, déplacement, renommage, bébé/ami, éclosion, rachat sans doublon,
  œuf unique, extensions, bonus de décoration bleu, cinématiques, quêtes).
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours de
  route, `./dev check` une fois à la fin, commits par responsabilité,
  **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD` (où l'on voit les commits de **code**),
  les `UNKNOWNS` mises à jour, captures, et la commande de lancement recopiée.
