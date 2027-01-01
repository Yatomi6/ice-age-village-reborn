# Prompt Codex — toutes les cinématiques (dialogues d'histoire) : inventaire et implémentation

Travaille en français. Lis `AGENTS.md`, `research/84-*` / `research/99-suite-niveau2.md`
(les dialogues d'histoire déjà décodés), `docs/progress/relais-quete-dialogue-sid-10.md`
et `crates/reborn-app/src/loading/intro.rs` + `village_levels.rs` (`story_for`,
`Dialogue::level_story`, `SecondScreen`).

Dump des fonctions décompilées (hors dépôt) : `~/tmp/reborn-exports/all.txt`
(`python3 tools/cases.py --addr 0x… --show --lines 40`,
`python3 tools/resumes.py --query dialogue`). Binaire :
`~/apks/iav_work/lib/arm64-v8a/libiceage.so` (adresse Ghidra = ELF + `0x100000`).

## La demande du propriétaire

> « Fais un prompt pour que ça regarde où sont les autres cinématiques et les
> implémente. »

## Ce qu'on sait déjà

Le client n'implémente qu'une partie des cinématiques :

- **sortie du tutoriel** (`TutorialExit::SecondStory`) et sa file
  `Dialog_NewStoryDialog_2_*` (7 répliques) ;
- **montées de niveau** : `village_levels.rs::story_for(level)` (table
  `0165903c`) ne couvre que les niveaux **4, 6, 10, 13, 15, 18, 19, 23, 25,
  27, 30** → séries `NewStoryDialog_3` … `NewStoryDialog_14`.

Or le `.LANG` contient beaucoup plus de familles de dialogues (comptées dans
`22.pak_000.bin`, hors dépôt) :

| Famille | Clés | Piste |
|---|---|---|
| `Dialog_NewStoryDialog_<n>_*` | séries **1 à 19** (plusieurs répliques chacune) | histoires de niveau / événements |
| `Dialog_BuckIce_Level21..34` | 1 par niveau | Buck à Dino World |
| `Dialog_DinoWorldDialog0/1/1a/2` | ~30 clés | ouverture du monde des dinosaures |
| `Dialog_DinoWorldUnlockPrompt` | 1 | prompt de déblocage |
| `Dialog_Expansion2_01..05` | 5 | dialogues de l'extension de territoire (`0050a68c`) |
| `Dialog_StoryDialog_3/4` | quelques-unes | autres histoires |
| `Dialog_BGTransition_Dialog/Popup` | 2 | transition de décor |
| `Dialog_LandExpansionIntroDialogueSid`, `LandExpansionDialogueManny1…Sid3` | — | `005094cc` |

## Ce qu'il faut faire

1. **Inventaire complet** : relever **toutes** les familles de clés
   `Dialog_*` du `.LANG`, et pour chacune : combien de répliques, qui parle
   (portrait / côté), la **fonction ou l'événement** qui la déclenche, et son
   état dans le client (implémentée / partielle / absente).
2. **Sources** : lire la **table `0165903c`** (le `story_for` dit qu'elle donne
   les séries par montée de niveau), et les fonctions qui ouvrent les autres
   (`004e7784`, `004e8604`, `005094cc`, `0050a68c`, `006f36cc`, `0072a8ac`,
   `006f56ac`…) : quel déclencheur (niveau, événement, achat, entrée dans un
   monde), quel acteur, quel fond, quelle durée d'attente.
3. **Implémenter** les cinématiques manquantes avec la **machinerie
   existante** (`Dialogue::level_story`, `Story`, `SecondScreen`, `P55`,
   `story_for`), sans réinventer un second système :
   - les **histoires de niveau** des séries non couvertes (complets : séries
     et lignes selon la source) ;
   - `BuckIce` (Dino World), `DinoWorldDialog*` + `DinoWorldUnlockPrompt`,
     `Dialog_Expansion2_*` (déjà une piste dans `0050a68c`),
     `LandExpansionIntro*`, `StoryDialog_*`, `BGTransition_*` ;
   - chaque cinématique ne s'ouvre que sur son déclencheur, une fois, et rend
     la main au jeu à la fin (retour de caméra, acteur, etc.).
4. Si un déclencheur (ex. Dino World) **n'existe pas encore** dans le client,
   le documenter dans l'`UNKNOWNS.md` et **ne pas inventer** : implémenter ce
   qui peut l'être (les dialogues par niveau / par événement atteignable),
   lister le reste.

## Ce qu'il faut livrer

1. Une **note** (`research/` numéro libre) : tableau **famille → clés →
   déclencheur → état** + les adresses.
2. L'**implémentation** des cinématiques atteignables.
3. Des **tests** : ouverture par le bon déclencheur, nombre de répliques,
   fermeture et retour au jeu, pas d'ouverture pour un niveau sans histoire.
4. Une **capture** d'au moins une nouvelle cinématique.

## Capturer ton écran

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 REBORN_DEBUG_MENU=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

Le menu debug (`F1`) a un champ **Niveau** (`+1` / `XP plein`) pour déclencher
les histoires de niveau. Voir `docs/progress/captures-ecran.md`.

## Règles

- **Aucune valeur inventée** : provenance pour chaque constante (adresse, table,
  clé `.LANG`, asset) ; sinon `UNKNOWNS.md`.
- Ne casse rien des lots validés (tutoriel et son saut, HUD, P19, menu,
  inventaire, déplacement, renommage, bébé/ami, éclosion, rachat sans doublon,
  œuf unique, extensions, bonus de décoration bleu, second dialogue du niveau 2).
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours de
  route, `./dev check` une fois à la fin, commits par responsabilité,
  **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD`, les `UNKNOWNS` ajoutées, la commande de
  lancement recopiée.
