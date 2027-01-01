# Prompt Codex — quêtes suivantes, animaux PNJ et onglet de quête

Travaille en français. Lis `AGENTS.md`, le problème **H** de
`docs/progress/problemes-2027-01-01.md`, les points **12**, **14** et **16** de
`docs/progress/problemes-2026-12-30.md`, et
`crates/reborn-app/src/loading/quest.rs` (+ `hud.rs` : `open_quests`,
`show_quest`, `quest_panel`, `quest_offer`, `quest_rect`, `carrier`, `offer`,
`successor`).

Dump des fonctions décompilées (hors dépôt) : `~/tmp/reborn-exports/all.txt`
(`python3 tools/cases.py --addr 0x… --show --lines 40`,
`python3 tools/resumes.py --query quête`). Binaire :
`~/apks/iav_work/lib/arm64-v8a/libiceage.so` (adresse Ghidra = ELF + `0x100000`).

## Les retours du propriétaire

> « Fais en sorte que les autres animaux PNJ apparaissent quand il le faut, et
> que les quêtes aussi, et que l'onglet quête soit fonctionnel. »

Trois volets, dans le droit fil de la fin du tutoriel :

1. **Quêtes suivantes** (problème H) : quand une quête est terminée, la
   **suivante n'est pas dévoilée** — elle doit s'ouvrir (nouvelle quête active,
   bulle sur son porteur, message `Quest_NewQuest`).
   Points de code : `quest::successor` (`log.active`, `quest_prereqs_met`,
   `ensure_active_status`), `unlocked_quests`, `Habitat::update`
   (`self.quest_def` / `quest_offer` / `quest_rect`), `QuestLog::on_entity_event`.
2. **Animaux PNJ** (problème H) : les **nouveaux animaux PNJ n'apparaissent pas
   dans le village**. Chaque quête a un porteur `QuestNPC` (`carrier(def)` =
   `intro_flag` `+0x104` comparé à `+0x340` de l'acteur, `offer(def)` pour
   l'icône/animation) : il faut que l'acteur correspondant soit **présent dans
   le village** quand la quête est ouverte, avec sa **bulle** au bon endroit
   (`quest_rect`, `0071e6bc` / `0071eae8`), et qu'il disparaisse quand la quête
   est terminée.
3. **Onglet de quête** (points 12, 14, 16) :
   - il doit afficher **« 1 »** quand une quête est disponible (point 12 — la
     clé `MessageHUD_Quest` est dans `22.pak_000`) ;
   - le **clic sur la bulle pendant le dialogue de Sid** doit ouvrir la quête
     (point 14 — voir `clicked_panel_phase`, `0071f160` → `006c89b0`) ;
   - l'**indice** `:HINT: Each family is composed of 2 parents and 2 children.`
     / `SHINT: Don't forget! Each family is composed of 4 members…` manque dans
     l'onglet de quête, et il arrive **en glissant** (point 16).

## Ce qu'il faut établir (sources Ghidra)

- **Le dévoilement** : à quel instant la quête suivante devient active
  (`006c9af0` / `006c89b0` / `004e5064`, message `Quest_NewQuest`), quelles
  conditions (niveau, prérequis, une seule quête active), et pourquoi le
  client ne la dévoile pas (le `successor` est-il appelé ? le porteur
  existe-t-il ? la bulle est-elle posée ?).
- **Les acteurs PNJ** : liste des acteurs `QuestNPC`, comment ils entrent dans
  la scène (marcheurs, personnages du `start.data`, acteurs d'histoire), et la
  condition d'apparition (`0071eae8`).
- **L'onglet / la bulle** : la source du compteur « 1 », l'animation de l'indice
  glissant, le clic sur la bulle pendant la réplique de Sid.

## Ce qu'il faut livrer

1. Une **note** (`research/` numéro libre) : dévoilement, acteurs PNJ, onglet
   et bulle — adresses à l'appui.
2. L'**implémentation** des trois volets.
3. Des **tests déterministes** : après `Breeding1` terminée, la quête suivante
   est active et son porteur/bulle présents ; l'onglet affiche « 1 » ; le clic
   sur la bulle pendant la réplique de Sid ouvre P24 ; l'indice glissant
   apparaît ; pas de bulle pour une quête terminée.
4. Une **capture** : le village avec le PNJ et sa bulle, l'onglet de quête
   ouvert avec le compteur.

## Capturer ton écran

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 REBORN_DEBUG_MENU=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

Le menu debug (`F1` → « Sauter le tuto ») met le village au niveau 2 avec
`Breeding1` terminée : c'est le point de départ pour voir la quête suivante.
Voir `docs/progress/captures-ecran.md`.

## Règles

- **Aucune valeur inventée** : provenance pour chaque constante (adresse, table,
  clé `.LANG`, asset) ; sinon `UNKNOWNS.md`.
- Ne casse rien des lots validés (tutoriel et son saut, HUD, P19, menu,
  inventaire, déplacement, renommage, bébé/ami, éclosion, rachat sans doublon,
  œuf unique, extensions, bonus de décoration bleu).
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours de
  route, `./dev check` une fois à la fin, commits par responsabilité,
  **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD`, les `UNKNOWNS` ajoutées, la commande de
  lancement recopiée.
