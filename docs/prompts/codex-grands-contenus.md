# Prompt Codex — grandes cinématiques et panneaux : bateau pirate, monde des dinosaures, onglet Amis

Travaille en français. Lis `AGENTS.md`, `research/278-cinematiques-dialogues.md`
(l'inventaire des familles `Dialog_*`), `research/277-dino-world.md` (U091–U094),
`research/28-mini-jeux-dino.md` (§3 Sid's Egg Rescue / `PIRATE_SHIP`, §4 Dino
World, `21_018` `SOCIAL`).

Dump des fonctions décompilées (hors dépôt) : `~/tmp/reborn-exports/all.txt`
(`python3 tools/cases.py --addr 0x… --show --lines 40`,
`python3 tools/resumes.py --query pirate` / `social` / `dino`). Binaire :
`~/apks/iav_work/lib/arm64-v8a/libiceage.so` (adresse Ghidra = ELF + `0x100000`).

## Le retour du propriétaire

> « Je crois que les dialogues dont il parle étaient déjà implémentés. Moi je
> parlais plus par exemple des **cutscenes du bateau pirate**, du **monde des
> dinosaures**, de l'**onglet Ami**, etc. »

Le lot `codex-cutscenes` a fait l'inventaire des familles `Dialog_*` et ouvert
les séries de niveau manquantes — utile, mais ce n'est pas ce qui est demandé.
Ce qui est demandé, ce sont les **grands contenus** du jeu :

## 1. Le bateau pirate et Sid's Egg Rescue

- **Bâtiment `PIRATE_SHIP`** (`MainLevelDescPirateShip`,
  `ElementName_Spe_UP13SidDiving` = « Sid's Egg Rescue »), débloqué au
  **niveau 11** (`21_018`), et le **mini-jeu `SID_DIVING_MINIGAME`** au
  **niveau 30** (`Minigame_SidDivingUnlockMessage`).
- **Dialogues** `Dialog_Pirate_Gutt / Shira / Squint_*` (20 clés, **aucune
  référence** dans le dump — à retrouver autrement : chaînes, tables,
  fonctions non décompilées, `cases.py --dossier`).
- **Tutoriel** `TutorialsUP13_SidDiving_Popup1..6` + `PopupNoToken`,
  **écran de fin** (`Minigame_SidDiving_*`), **règles**
  (`Minigame_SidDivingInstructions1/2`).
- À faire : décoder **quand** la cinématique du bateau se déclenche (niveau ?
  achat ? premier clic ?), l'implémenter, puis le **panneau du mini-jeu** (au
  minimum : ouverture, écran de règles, écran de fin ; le jeu lui-même si les
  règles sont décodables).

## 2. Le monde des dinosaures

- Le lot `codex-dino-world` a livré le **catalogue filtré par `list_a`** et les
  **parcelles `IceAgeDinoMap`** ; restent **U091** (bascule/transition), **U092**
  (sauvegarde par monde), **U093** (scène : `amz/start_dino.data` existe dans le
  cache, le client lit `start.data`), **U094** (prompt, Buck, quêtes).
- **Dialogues** : `Dialog_DinoWorldDialog0/1/1a/2`,
  `Dialog_DinoWorldUnlockPrompt`, `Dialog_BuckIce_Level21..34`.
- À faire : suivre ces quatre inconnues jusqu'à **entrer dans le monde
  dinosaure** (chargement de `start_dino.data`, sol/parallaxe/fond jungle),
  l'y voir avec le HUD et le catalogue Dino, en ressortir, et déclencher les
  dialogues (prompt au niveau 24+, Buck).
- Le déblocage est au **niveau 25** (`21_018` `DINO_WORLD`), gratuit au 35.

## 3. L'onglet Amis (écran social)

- `21_018` `SOCIAL` est débloqué au **niveau 6** ; textes : « Friends Map »,
  « Play With Friends », « Invite Friends », « Your Village Status … »
  (`MainHelp_Gameplay_*`, `.LANG`), plus `MainItem_World` /
  `MessageToDinoWorld` vus par `008184a0`.
- À faire : décoder **le panneau** (table, fiches, onglets, boutons) et
  l'implémenter : ouverture depuis le bouton/menu, contenu (« Friends Map »),
  fermeture, et ce que font les boutons (visiter, inviter, envoyer un cadeau,
  réputation). **Un bouton dont l'effet n'est pas décodable reste affiché mais
  inactif** et son inconnue va dans `UNKNOWNS.md`.

## Ce qu'il faut livrer

1. Une **note** (`research/` numéro libre) par volet : déclencheur, table,
   fiches, `.LANG`, adresses.
2. L'**implémentation** de ce qui est décodable, pour les trois volets, dans
   l'ordre où c'est le plus sûr : **l'onglet Amis** (panneau), **la
   cinématique du bateau pirate** (+ panneau du mini-jeu), **Dino World**
   (bascule, scène, dialogues).
3. Des **tests déterministes** par volet (ouverture par le bon déclencheur,
   contenu, fermeture, pas de bouton inventé).
4. Une **capture** par volet (écran virtuel, hors dépôt).

## Capturer ton écran

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 REBORN_DEBUG_MENU=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

Le menu debug (`F1`) a un champ **Niveau** (`+1`, `XP plein`) pour atteindre
les niveaux 6 (Amis), 11 (bateau), 25 (Dino World). Voir
`docs/progress/captures-ecran.md`.

## Règles

- **Aucune valeur inventée** : provenance pour chaque constante (adresse, table,
  clé `.LANG`, asset) ; sinon `UNKNOWNS.md`. Ce qui n'est pas décodé n'est **pas
  présenté comme le jeu**.
- Ne casse rien des lots validés (tutoriel et son saut, HUD, P19, menu,
  inventaire, déplacement, renommage, bébé/ami, éclosion, rachat sans doublon,
  œuf unique, extensions, bonus de décoration bleu, séries de cinématiques
  ouvertes).
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours de
  route, `./dev check` une fois à la fin, commits par responsabilité,
  **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD`, les `UNKNOWNS` ajoutées, la commande de
  lancement recopiée.
