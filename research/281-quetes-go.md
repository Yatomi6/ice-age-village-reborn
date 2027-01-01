# 281 — Boutons GO des quêtes, navigation et état des tâches

Sources : dump de `libiceage.so` (`~/tmp/reborn-exports/all.txt`, adresses
Ghidra = ELF + `0x100000`), tables `21_003` / `21_004` et ressources
`19_008`, `28_000`, `28_002`, `24_004` du cache privé. Les routes restent
bornées au monde standard ; les services sociaux, collections et contenus
spéciaux absents du client ne sont pas simulés.

## Présence du bouton

- `006cd734` ignore la ligne lorsque le compteur a atteint la cible, puis
  appelle `006cddc0` pour déterminer si la commande GO existe. Le même
  prédicat est consulté par `006ce860` avant de dessiner les fiches 19 et 20
  (`28_000`, `Quest_GoToBTN`, police `1_001`).
- `006cddc0` autorise directement les kinds 2, 6, 8, 13–17, 25, 27, 30–33,
  44, 45, 48, 49 et 51. Kind 1 est autorisé sauf si l'entité trouvée dans le
  village est de type 4.
- Pour les kinds 4, 10, 11, 12 et 29, le prédicat cherche la cible selon le
  `f0` brut : nom (`2`, `0050d0e4`), type/sous-type (`1`, `0050d06c`) ou type
  (`0`, `0050d010`). Pour kind 12, la valeur `c/d` au `+0x7c` doit rester
  unitaire ; kind 11 visant `ani_sloth` est refusé en mode nom. Si la recherche
  échoue, `Expansion1_Task1` garde la commande ; le kind 7 ne la garde que pour
  ce nom exact.
- Le kind 21 passe lorsque le test de complétion de collection dans
  `00499b00(..., 7)` réussit. Le kind 50 passe uniquement lorsque l'état de
  `UP13SidDiving_T0` vaut 1. Ces états ne sont pas fournis au client actuel.

## Destination du clic

- `006cd734` fait un hit-test strict dans le rect du bouton 19, puis appelle
  `0050bf6c`. Exceptions GO : kind 10 de `Breeding1`, les noms
  `VisitFriend1_Task1`, `UP3_AddRandom1_Task1`, `UP2_TutorialSC2_Task1`,
  `Inventory1_Task1`, `Expansion1_Task1`, et les quêtes `SocialCurrency2`,
  `UP2TutorialSC1`/`UP2TutorialSC2` ferment P8 sans `0050bf6c`.
- Kinds 4, 11, 12, 29, 30 et 48 résolvent un objet par le mode de tâche, puis
  `0050bf6c` appelle `008697e0(x, y − 160/zoom, zoom, 50, 0,4, camera)` sur
  l'ancre `+0x240/+0x244` (`00869888`, `00869948`). `Projection::focus_task`
  garde le zoom courant, le seuil spatial 50 et l'ancre Y décalée de
  `FOCUS_LIFT / zoom`. Kinds 9 et 18 ont aussi un chemin caméra, mais
  `006cddc0` ne leur accorde pas de bouton.
- Kinds 1, 2 et 7 passent par `006d048c`, puis `0049437c`. `f0=0` mappe
  `d=0→0`, `d=2→2`, `d=3→7`, sinon `1`; `f0=1` mappe le bas de `d/e` en
  `0/1/2/7` (la branche `1` est refusée si le demi-mot haut est non nul) ;
  `f0=2` utilise le type de l'entité trouvée dans `21_001`. Ces catégories
  sont maintenant raccordées à `open_catalog` pour les kinds 1/2. Le kind 7
  `Expansion1_Task1` suit l'exception de fermeture ci-dessus. Le kind 2 des
  tâches `UP8_HomeTree1_Task1`, `Decoration2_Task1` et `UP1Decoration2_Task1`
  passe par une séquence spéciale d'inventaire/tutoriel dans `0050bf6c` ; le
  client refuse leur route générique au lieu d'inventer cette transition.
  `006d048c` redirige aussi vers P19 catégorie 10 si l'objet runtime porte
  `+0x6c == 3`; ce marqueur ne se mappe pas encore à une valeur décodée de
  `21_001` et reste U038.
- Kind 10 demande le panneau 30 (`00493fcc`). Kind 21 demande Collections
  (`004c888c`, puis `00497640`, panneau 21). Les kinds 44 et 45 résolvent une
  liste d'entités ; les kinds 6/8/25/27/31–33/49/50/51 ont des branches
  sociales ou spéciales. Leurs destinations ne sont pas toutes disponibles
  dans le client ; aucune destination de remplacement n'est autorisée.

## Flèche orange après GO

- `0050bf6c` appelle `004d1404(UI, cible, 1, ..., 0, 0)` pour les kinds 4,
  11, 12, 29, 30 et 48. `004d1404` utilise l'index directionnel 1, charge le
  sprite de marqueur dans `UI+0x1750`, l'anime et l'ancre sur `cible+0x264`,
  `cible+0x268` moins la hauteur courante de la **flèche** (`0078baac` lit sa
  frame, pas celle de la cible), multipliée par l'échelle monde et le zoom.
  L'entrée directionnelle 1 de `01658620` vaut 52 (vérifiée dans l'ELF privé;
  le tableau brut reste hors dépôt), identique au pointeur orange du tutoriel
  (`01673110[1]`, [223](223-quete-clic-bulle-fleche.md)).
- Le garde `DAT_019b2b90 == 0` de `0050bf6c` est satisfait au démarrage ARM64 :
  l'adresse Ghidra moins `0x100000` (`0x018b2b90`) tombe dans `.bss` de
  `lib/arm64-v8a/libiceage.so` (`0x018ab1b0`, taille `0x03c960`), et les
  20 233 fonctions du dump n'en montrent aucune écriture (quatre lecteurs).
  La valeur est donc zéro à l'initialisation ELF; une mutation externe au dump
  n'est pas couverte.
- `005f73c0` avance cette animation à chaque image (`UI+0xcc0`) et recalcule
  son ancre depuis la cible, la hauteur, le zoom et l'échelle de projection.
  `Projection::go_target_arrow` reprend ce placement et le HUD rend l'animation
  52 après la fermeture de P8; le test privé vérifie que l'ancre suit le pan.
- `004d1404` remet `UI+0x188a` à zéro. `0049437c` et `00497640` peuvent le
  remettre à un; `005f68d0` détruit alors le marqueur. L'invalidation complète
  par transitions UI n'est pas encore reliée au client (U038). Les autres
  appels de `004d1404` pour les kinds 44/45/50/51 restent hors des routes GO
  implémentées et n'affichent pas de destination inventée.
- Le client conserve la quête propriétaire avec la tâche et ne peint plus le
  marqueur quand `QuestLog::is_task_done` confirme sa fin. Le test privé
  `go_to_placement_private_cache` échouait avant ce contrôle et passe après;
  l'invalidation générale des autres transitions reste distincte (U038).
- Capture privée isolant la flèche après GO (scène/cache réels, HUD superposé
  omis pour le contrôle visuel) : `/tmp/quest-go-arrow-after.png` (hors Git).

## Taille de la paroi peinte

- Le chemin GO (`0050bf6c` → `008697e0`) recadre la caméra avec le zoom
  courant; `Projection::focus_task` n'affecte pas l'échelle de l'objet. Dans
  le client, `prepare_building` donne actuellement `0.5` à `Placement.scale`
  (annoté `004c78b8`), puis le rendu applique `zoom × scale × sheet.factor`.
- Cette attribution n'explique pas à elle seule une différence perçue :
  `004c78b8` n'est pas dans le dump et l'exécution exacte de l'échelle des
  objets reste ouverte dans [107](107-v1-taille.md) §5. Aucune capture
  originale comparable n'a été fournie; aucune correction numérique n'est
  donc appliquée. La mesure/comparaison de la paroi est à inscrire au registre
  partagé par l'intégrateur (entrée candidate U098).

## Événements et P8

- `research/12-quests.md` relie le kind 1 à l'achat/pose (`00709fec`,
  `004dcfd0`), le kind 2 à l'achat d'un animal, le kind 4/29 au changement de
  pose confirmé (`006f1e9c`), le kind 10 à l'adoption (`00670858`), le kind 11
  à l'installation, le kind 12 à la famille complète (`0063f4ec`, `004e56fc`),
  le kind 9 à la récolte, le kind 18 au nourrissage (`0070df88`) et le kind 38
  à la pose d'un objet issu de l'inventaire (`004dcfd0`).
- Dans le client, la pose d'un achat envoyait seulement `on_village_objective`
  kind 2 ; `QuestLog::on_placed` existait mais n'était pas appelée. Le
  nourrissage, la récolte et le contrôle de famille ont leurs chemins distincts
  et ne doivent pas être convertis en incréments génériques.
- La pose confirmée depuis l'inventaire distribue kind 38 via le modèle
  d'incrément (`006c6428`) à chaque quête commencée, uniquement si l'objet
  existe dans le stock au moment de la validation.
- `006ce860` choisit la fiche 17 en cours, 16 si `compteur >= cible`, et 15 si
  l'état de saut (`task+0x80` ou `UI+0x12010`) est actif. Le texte et son
  compteur gardent l'espacement vertical 9 de `006cfa08`; la fiche 14
  (`24_004`, frame 285) est dessinée à l'ancre brute `(1567,262)` quand la
  tâche est terminée. `research/176-quete-objectifs.md` donne les géométries.
- Avant ce lot, `quest.rs` utilisait toujours la fiche 17, ne dessinait aucune
  coche et construisait GO uniquement pour la première tâche de `Breeding1`.
- Le cache privé confirme `Placement1_Task1` (kind 4) et `Placement1_Task2`
  (kind 29) avec deux GO. Le test vérifie les deux hit-tests, le déplacement de
  caméra et l'événement de complétion.
- Captures de test hors dépôt : `/tmp/quest-go-placement-fr.png`,
  `/tmp/quest-go-p8-fr.png` et `/tmp/quest-go-p8-done-fr.png`.

## Limites à reporter

L'U038 existante reste à réviser par l'intégrateur : le bouton Skip (fiches
21/22, `MainSkip`, `Quest_SkipBTN`, appel `004e3cf4` puis coût `006d03fc`),
`UI+0x12010`, P21/collection, `UP13SidDiving_T0` et les services sociaux ne
sont pas raccordés. La comparaison chiffrée avec une capture originale n'a pas
été effectuée (aucune capture originale n'a été fournie pour ce lot), pas plus
que l'essai propriétaire. Le lot ne
modifie pas les registres partagés `UNKNOWNS.md` et `PROGRESS.md`.