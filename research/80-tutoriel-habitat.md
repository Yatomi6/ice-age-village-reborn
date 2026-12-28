# 80 — Suite du tutoriel Habitat (P0)

Sources ARM64, adresses Ghidra (ELF + 0x100000). Complète [79](79-hud-habitat.md).

## Pas 0 → 1 : bouton STUFF (P0/79)

- `FUN_004954b4(UI, 0, 0)` bascule `UI+0xa27` (`^= 1`), joue
  `sfx_ui_expand` / `sfx_ui_retract` et met à jour les fiches du tiroir. En fin
  de fonction, si `UI+3b8` existe et que `UI+a30 == 0 || UI+ab9 != 0`, elle
  appelle `FUN_006f7164(UI+3b8, 0)`.
- `FUN_006f7164` lit l'entrée courante du gestionnaire (`+0x70`) et compare
  `slot+0x30` (`006faf2c`, table `01673320 = [0,1,2,3,22]` indexée par
  `+0x64 - 1`) à l'argument. Égalité → `FUN_006f7114` → `slot+0x28`
  (`006faf54`). Le compteur est incrémenté avant le `switch`.
- `004954b4` est le callback de la fiche 79 (lié dans `005e0850`, cas 0).
  Le filtre `006fb1b0` (compteur 1) accepte `(P0, 0x4f)` seulement si
  `UI+a27 == 0`. La cible tactile du bouton suit `6642c0` :
  `[a-2,a+w+2] × [b-2,b+h+2]`, élargi de 10 en X pour 79/87 si `*1982e88 == 0`.
  Boîte logique de 79 : `(850,532) 100×100` (research 68 §4).

## Pas 1 : Shop (P0/87)

- Cas 1 de `006faf54` : clé `.LANG` `TutorialsTutorial_1_Habitat_Shop`,
  `FUN_006f6804` sur le gestionnaire, puis `006f6d24(manager, 0, 3,
  X87 - 50, Y87, 0, 0)`.
- `006f6d24` choisit `DAT_01673110[direction]` = `50` (table
  `[49,52,51,50]`), charge `/24` entrée 4 (`24_004`) et lance l'animation 50.
  `004db290(UI, 0, 0x57, 2/3)` donne X/Y de la fiche 87 ; `01658690 = 50.0`
  et `019860d0 = 1.0` en profil standard (≥ 321 px) : origine
  `(X87 - 50, Y87)`.
- Filtre `006fb1b0` (compteur 2) : accepte `(P0, 0x57)` ou `(P0, 0x4f)` si
  `UI+a27 == 0`. Le clic sur 87 appelle `004d0708` → `00494228` : ouverture du
  panneau `0x13` (`FUN_00497640(UI, 0x13, 0, 1)`), `offline_store`, puis
  `FUN_006f7164(UI+3b8, 1)`.
- Cas 2 : `005250d4(UI,1)` pose `+0x11ff5 = 1`, `0049437c(UI,0,1,-1)`,
  `006f6830(UI+3b8, 0)` masque la bulle, `004951e8(UI, "ani_sloth", 1, 1)`.

## Vérification des flèches et de l'enchaînement (29/12)

- La flèche du cas 0 est l'animation 52 de `24_004` : son premier AFrame
  porte `flags = 2` (miroir Y). La flèche du cas 1 est l'animation 50 : son
  premier AFrame porte `flags = 4` (quart de tour horaire). Le rendu
  `Sprite::draw_flags` applique maintenant le masque 4 autour de l'origine
  du sprite (`0078c64c`) en plus des miroirs X/Y ; l'ancien chargement
  refusait `flags & 0x3c` et bloquait donc tout le HUD sur l'écran de logo.
- Les animations 52 et 50 bouclent (`0085664c(..., -1, 0)`). Le temps de la
  flèche est remis à zéro à chaque transition de cas, comme un nouveau
  lecteur créé par `006f6d24`.
- `dialogue_open` est remis à faux quand P55 se ferme ; les relâchements
  suivants sont alors filtrés par `006fb1b0`. Vérifié à l'écran : clic sur
  STUFF → bulle `Shop` + flèche 50 tournée vers Shop ; clic sur Shop →
  bulle, portrait et flèche masqués, `OBJECTIFS`/`MENU` restent.

## Limite U030

Le client implémente pas 0 → pas 1 (sur relâchement de STUFF) et pas 1 → 2
(sur relâchement de Shop) : bulle `Shop`, flèche animation 50 et masquage de
la bulle au cas 2. Il ne dessine ni l'animation du tiroir `004954b4` (fiches
78/79/85/87/83/99/91 et libellés 90/86/84/100/98), ni le panneau `0x13`, ni
les cas 2–4 suivants. Ces éléments restent U030.

## Ouverture standard du tiroir et sortie

004954b4, branche d'ouverture hors événement (00675070 différent de
3, test de promotion négatif, UI+11fe8 nul). L'écriture à 0x270
(78 × 8), mot 7, choisit 0x72. Les mots 6 de 87 et 85 valent 51
et 50. 00495f8c active 78 et masque 79 quand le deuxième argument
est nul. Dans 24_004, l'animation 114 contient six rangs dont les
frames étendues 391 à 394. La dernière compose les cinq icônes,
les rectangles bleus et la base. Le marqueur final ne produit aucun
pixel. On affiche le cycle du sprite, puis son dernier rang pour
le contrôle au repos. Le relais exact aux boutons individuels,
les libellés pendant le mouvement et les promotions restent U030.

Les associations de [68 §8](68-hud-1to1.md) sont confirmées aux
appels 005992bc, 00599440, 00599c74, 0059b6a8 et 0059b848
(adresses Ghidra). 00619cb0 pour langues 0 à 4 choisit 005e0050,
slot 0x51e (offset 28f0), échelle 1 et ombre à (+1,+1).
004c0654–004c077c sélectionne 1_004 pour le profil latin standard.
00494228 referme le tiroir ouvert par 004954b4(UI,1,1) avant P19.

## Frontière des interactions vérifiées

006fb1b0 au compteur 3 filtre P19/32. Dans 19_019, la fiche 32
est enfant de 95, sprite 201, frame 0. 004951e8 exige les deux
résolutions 00683f84 et 006ad93c. 004d5a1c ne transmet 2 à
006f7164 que sur une branche avec indice -1. Le filtre seul
ne prouve donc pas l'achat. Au compteur 4 le filtre admet un
panneau -1 ou le couple (99999,0x15b38). Le cas 3 de 006faf54
appelle 004d1394 puis efface UI+12025 et UI+12027 avant 004c8b5c.
Le cas 4 marque +38 et appelle 006f84ac. Cela ne démontre pas
la fin de l'ensemble du tutoriel.

## File initiale complète et horloge

006f9fc8 ajoute exactement deux entrées par 006f68a8, constructeurs
006fae30 et 006fb2c0. Les relocations de 01985cf8 et 01983f58 mènent
à 006f73c4 et 006f73f0. Chacune démarre via 004973d8 → 006f7114.
Le slot +40 renvoie 1 (006f86a0 et 006fb8a4). Les compteurs ci-dessous
sont ceux après l'incrément du slot +28.

- Habitat, vtable 01932e70. 006faf2c et 01673320 donnent les événements
  0, 1, 2, 3, 22. 0070a9c4–0070a9f0 exige +35e actif puis le bit bas
  de 00856934(objet+118) avant 004973e0(UI,3). Le cas 4 arme +38.
  006faed4 exige compteur 5, +38 actif et delta non signé ≥ 1001.
- Animal, vtable 01932f10. 006fb418 et 016733bc donnent 4, 5, 7, 22.
  006fb440 cherche dans la liste UI+1de8 le premier objet avec successeur,
  modèle de type 0 et bit bas de 0073dae4 nul. Il mémorise son adresse
  en +68. 006fb760 filtre ensuite par identité, puis par P6/3. Le cas 1
  cache la bulle et cible cette fiche avec direction 2 et décalage
  (232,36) multiplié par le facteur global (016731d8/1dc). 004b0a54
  et 004af21c transmettent 4 et 5 via le contrôle de type 006fb7f8.
  006fb360 au compteur 3 appelle directement le slot +28, même sans
  événement 7. Le compteur passe à 4 et arme +38. Au compteur 4,
  la sortie exige un delta strictement supérieur à 1000.
- 006f84ac et 006f84d4 lisent 00825060 pour l'origine puis le delta.
  006f872c → 006f67ac → 006f6aac active l'entrée suivante. À épuisement,
  si UI+a30 est nul, il passe à 1 puis 004cc21c et 004b5114 sont appelées.
  L'indice devient -1. Cela termine cette file, sans preuve concernant
  les tutoriels ultérieurs. Le code moteur reçoit les événements déjà
  filtrés. Il ne simule ni opération de marché ni écriture de sauvegarde.
  004ac95c peut transmettre 22 après expiration de UI+11e94. Ce signal
  n'est pas nécessaire pour terminer les deux entrées par l'horloge.

### Sélection de la carte en boutique

0062c6fc compare le nom de la cible à chaque entrée de UI+ff0..ff8.
L'indice brut peut être corrigé par des entrées étendues et des offres
(UI+12002, +1c88). La voie standard groupe par trois via 005f1edc.
Le rang dans la page sélectionne 32 + 5 × rang. Le rang 0 ou 1
active la fiche 133 avec animation 51, le rang 2 choisit 50. Une
branche spéciale passe par la fiche 29 et l'animation 49.
Le filtre 006fb1b0 ne garantit pas la composition de la page.

### Pourquoi le rang brut ne suffit pas

Dans le cache contrôlé, la jointure par nom de 21_001 et 21_002 trouve
la cible de 006faf54. Pour type 0, sous-type 0, monnaie 0, le chemin
sans remplacement de catégorie de 0049437c écrit 0 en UI+1134,
-1 en UI+1138 et appelle 00621a90 avec 3. Le cas par défaut interroge
006aea64, écarte les entrées dont +6c vaut 3 puis copie vers UI+ff0.
006aea64 compare le niveau joueur (+4c0 puis +280) au paramètre 0x337
et peut appeler 006ae5fc. Le tri 0065809c utilise 006afecc quand
l'argument 11 est nul. Le comparateur donne priorité aux entrées
de seuil +64 atteint, teste 006b2064 et départage notamment par
+30 signé. 006b2064 dépend de 00676258, de l'octet modèle +140
et selon le chemin de la liste joueur +e8..f0 ou du monde. Les valeurs
de ce profil initial et le filtrage complet restent à prouver avant
de choisir les autres cartes. Ne pas prendre les voisins de 21_002.

Les deux compteurs dépassent leurs cas si 22 est effectivement transmis
pendant la dernière attente. Le moteur distingue cette sortie des cas
de l'épuisement normal. Aucune émission de 22 n'est présumée.
