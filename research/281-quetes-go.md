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
- Captures de test hors dépôt : `/tmp/quest-go-placement-en.png`,
  `/tmp/quest-go-p8-en.png` et `/tmp/quest-go-p8-done-en.png`.

## Limites à reporter

L'U038 existante reste à réviser par l'intégrateur : le bouton Skip (fiches
21/22, `MainSkip`, `Quest_SkipBTN`, appel `004e3cf4` puis coût `006d03fc`),
`UI+0x12010`, P21/collection, `UP13SidDiving_T0` et les services sociaux ne
sont pas raccordés. La comparaison chiffrée avec une capture originale n'a pas
été effectuée (aucune capture originale n'a été fournie pour ce lot), pas plus
que l'essai propriétaire. Le lot ne
modifie pas les registres partagés `UNKNOWNS.md` et `PROGRESS.md`.