# 99 — Sortie du tutoriel : déclencheur, niveau 2, second dialogue

Complète [82](82-file-habitat-animal.md), [84](84-suite-dialogue.md) et
[92](92-marcheurs.md). Adresses **Ghidra** de `libiceage.so` ARM64 de travail
(`/home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so`, hors dépôt) ;
l'ELF est à `Ghidra − 0x100000`. Les preuves sont des sorties privées hors
dépôt (`/tmp/suite-decomp1.txt` à `6.txt`, `/tmp/fn4e7784.asm`,
`/tmp/fn_tail.asm`). `FUN_004e7784` dépasse le temps de décompilation
(échec à 600 s, environ 62 Ko) : son cas 2 est établi par le désassemblage
`llvm-objdump`, ligne par ligne.

## 1. La fin de la file locale ne termine pas le tutoriel

`006f6aac` (fin de file, gestionnaire `UI+3b8`) incrémente l'index `+0x70`.
Quand l'index atteint le nombre d'éléments, et seulement si `UI+0xa30 == 0`,
il écrit `UI+0xa30 = 1`, appelle `004cc21c`, puis `004b5114`, et remet
l'index à `-1`. Il ne change ni le niveau ni le panneau ni le dialogue.

- `004cc21c(UI)` : si `UI+0x3b8 != 0` et niveau `player+0x280 < 2`, écrit
  `UI+0x11ff6 = 1`, puis appelle `006f69ac` ; ferme le panneau 3 par
  `004bcc38(UI, 3, 0)` dans tous les cas.
- `004b5114(UI)` : sauvegarde conditionnelle. Retourne sans sauvegarder si
  `00642ca4()` est non vide, si `UI+0xf56 != 0`, si `006c9aa4(...,"Breeding1")`
  échoue (bit 0 nul), ou si `UI+0xaba != 0`. Sinon construit l'état de
  sauvegarde et appelle `0048d2e4` (`IceAgeMap` ou `IceAgeDinoMap` selon
  `UI+0x11fe8`), puis `0048d4fc` et `004b6fec`. Le résultat de ces gardes sur
  le profil standard n'est pas vérifié ici (voir limites).

## 2. Déclencheur de la suite : XP de sortie dans la boucle principale

Dans la boucle `004a9328`, l'assemblage ELF `0x3ac9e8`–`0x3aca24`
(Ghidra `004ac9e8`–`004aca24`) teste, dans cet ordre :

1. la pile de panneaux `UI+0x240` non vide et l'identifiant du sommet
   `*(int *)(UI+0x240 − 4) == 0` (panneau P0 au sommet) ;
2. `UI+0x11ff6 != 0` (armé par `004cc21c`) ;
3. bit 1 de l'octet `UI+0xcd1` non nul.

Alors seulement il appelle `00510318(UI, 1, 1)` : `w1 = 1` (delta XP),
`w2 = 1` (autorisation de montée de niveau). Les arguments sont visibles
aux ELF `0x3aca18`–`0x3aca24`. C'est la seule écriture d'XP de sortie
trouvée dans cette boucle ; l'autre appel `004ab8c4` transmet `delta = 0`.

`00510318(UI, delta, level_up)` (décompilé) :

- ajoute `delta` à `[UI+0x4d0]->[+0x328]->+0x284` (XP courante) ;
- si `level_up & 1` et `006ed124(player+0x4c0)` est vrai, boucle
  `00526f88(UI)` tant que `006ed124` reste vrai ;
- écrit `UI+0xa00 = 0x5dc` et pose le bit 0 de `UI+0x8e0`.

`006ed124` compare la XP au seuil de `21_011`. Pour un profil neuf
(niveau 1, XP 0), le seuil niveau 1 → 2 lu par `level_steps`
(`crates/reborn-formats/src/tables.rs`, `21_011`) vaut `1` : l'XP accordée
par `004aca24` suffit exactement à passer au niveau 2.

## 3. Passage au niveau 2 (`00526f88`)

`00526f88(UI)` (décompilé, sortie privée) :

- remet à 0 `[UI+0x4d0]->[+0x328]->+0x284` (XP) ;
- incrémente le niveau `[UI+0x4c0]->+0x280` de 1 ;
- appelle `007f2318(manager, niveau)` ;
- calcule le titre (`UI+0x9ec`) et la récompense (`UI+0x9f0`) depuis les
  réglages `0x34c`, `0x34b`, `0x3ef`–`0x3f3`, `0x34d`, `0x34e` (exposant
  `powf`) et `00530b04` ;
- parcourt la liste de paliers `UI+0xaf0..+0xaf8` (`21_018`) et retient
  l'entrée dont `+0x84 == niveau` dans `UI+0xb08` ; efface cette entrée si
  elle porte `DINO_WORLD_UNLOCK` et que `player+0x350` est nul ;
- écrit `UI+0x11fec = 1` ; crédite le portefeuille par deux appels
  `008085cc(devise, 1/0, montant, 1)` (les montants viennent du calcul
  précédent) ;
- ouvre le panneau `0xb` par `00497640(UI, 0xb, 0, 1)` ;
- si `UI+0x11ff6 != 0` : écrit `UI+0xa23 = 0`, `UI+0x11ff6 = 0`,
  `UI+0x11ff7 = 1` ;
- appelle `004cc270(UI)` ; joue `sfx_ui_level_up` ; appelle
  `006c6428(manager, 3, niveau, ...)` (quête de type 3 = niveau joueur) ;
  réarme les sauvegardes et journaux ; si `UI+0xa30 != 0` et `11ff6 == 0`
  appelle `00499b44(UI, 0)` et `004fdb50(UI)` ; si niveau == 3 demande la
  permission de notification.

Effets visibles sourcés du passage 1 → 2 : niveau du profil à 2, panneau de
récompense `0xb` ouvert, `sfx_ui_level_up`, titre/icône de niveau
(`UI+0x9ec/+0x9f0`), palier débloqué `UI+0xb08`, crédit de pièces et de
glands par le calcul de récompense, et bascule des drapeaux de tutoriel
`11ff6 → 11ff7` avec `a23 = 0`. La composition visuelle complète reste U030.

## 4. Fermeture du panneau `0xb` et appel du second dialogue

`004bcc38(UI, 0xb, 0)` (décompilé dans `suite-decomp5.txt`) contient, dans
son `switch`, le cas `0xb` : `*(ushort *)(UI+0xabe) = 0x100`. Les handlers de
fermeture UI testent ensuite l'octet bas de `UI+0xabe` (ou `0xff < ushort`),
le remettent à 0 et appellent `004d1858(UI)` :

- `004d1708` (fin de `004d1118` → `004d1708`) ;
- `004ca7b4`, `00531cf0`, `0049cf14`, `006da8cc` (même motif test/efface/
  appel, décompilés).

`004d1858(UI)` (décompilé) :

- compare le niveau au réglage `0x2ea` via `0067cd78` et pose
  `00645584()+0xb4d = 1` en cas d'égalité (avec garde `+0xb4e == 0`) ;
- ferme les panneaux `0x2b`, `0xb`, `0xc` par `004bcc38` ;
- appelle `006c57b8()`, `004c9264(UI)`, puis
  `004e7784(UI, str, player+0x280)` (appel à `004d1930`) ;
- appelle `004fd880(UI, niveau)`, `004fd9e8(UI, niveau)` ; si
  `player+0x363 == 0`, `007f93e4()+0x94 != 0` et `≤ niveau`, pose
  `UI+0xad7 = 1` ;
- joue `sfx_ui_confirm`, appelle `00669dd8(manager, niveau, 1)` ; si
  `UI+0xa30 != 0` appelle `00499b44(UI, 0)` et `004fdb50(UI)` ;
- appelle `006bddac`, `004b6418`, `006453cc`, `006ad270`, `006ad288` et
  journalise `"LevelUp"`.

Autres appelants de `004e7784` :

- `004a9328` à `004a9a58` (Ghidra) : si `UI+0x17a0 != 0`, `UI+0x17d5 == 0`,
  `UI+0x17ac == 0`, `UI+0x2e4 != 0`, appelle `004e7784(UI, str, niveau)`
  puis remet `UI+0x2e4 = 0`. Ce chemin sert aux niveaux qui posent `UI+2e4`
  (par exemple ELF `0x3e9c74` dans une autre branche de `004e7784`). Pour le
  niveau 2, l'appel passe par `004d1858`.
- `006c9af0` à `006c9ea4` : appelle `004e7784(..., -1)` ; aucun cas de la
  table de niveaux ne correspond à `-1`.

## 5. `004e7784` cas niveau 2 (ELF `0x3e77c0`–`0x3e8620`)

`004e7784(UI, arg1, niveau)` ignore son deuxième argument (`x21` chargé en
`001e77b4`, jamais relu). Test `cmp w19, #2 ; b.ne` à ELF `0x3e77c0`.

1. Récupère les acteurs 0 et 1 par `006c5240(UI, 0)` et `006c5240(UI, 1)`.
2. Repositionne le **premier** acteur par
   `0073cdfc(0065bfd0(8, 7), 0065c000(8, 7), acteur0)`. `0065bfd0(a,b) =
   DAT_01986850 * (a − b)` et `0065c000(a,b) = DAT_01986854 * (a + b)`.
   `0073cdfc` écrit les coordonnées de grille en `+0xe0/+0xe2` (via
   `0065bf68`/`0065bf9c`) et les positions flottantes en `+0x240/+0x244`.
3. Directions : acteur 0 → `0071ed54(acteur0, 3)`, `0071b24c(acteur0)`,
   `0071ed8c(acteur0, 1)` ; acteur 1 → `0071ed54(acteur1, 2)`,
   `0071b24c(acteur1)`, `0071ed8c(acteur1, 1)`.
   `0071ed54` règle direction et lecteur d'animation ; `0071b24c` mémorise
   les coordonnées ; `0071ed8c` crée le lecteur si `+0x110 == 0` puis
   `0085664c`. Le second argument passé à `0071ed8c` vaut 1 dans les deux
   appels.
4. Ferme la file `UI+0x3a8` par `006f3dfc(&UI+0x3a8, 1)` puis pose une
   attente de 1000 ms par `006f3c24(&UI+0x3a8, 1000)`. Le compteur
   `UI+0x11f10` est décrémenté du delta `UI+0xcc0` à chaque image et marque
   la fin quand il atteint 0 (`004ac69c`), soit delta cumulé ≥ 1000 ms.
5. Si `UI+0xb34 != 0` : saute à `0x3e85f8` (pas de dialogue, libère la file
   `006f3dfc(&UI+0x3a8, 0)`). L'attente de 1000 ms a déjà eu lieu.
6. Sinon sept appels `006f36cc` (type `4`, fond `303`, champs latéraux de
   pile `+18`/`+28` alternés `1, 0, 1, 0, 1, 0, 1`), aux ELF `0x3e79c4`,
   `0x3e7bb4`, `0x3e7da8`, `0x3e7f98`, `0x3e818c`, `0x3e837c`, `0x3e8574`,
   avec les clés :

   | # | Clé | Côté |
   |---|-----|------|
   | 1 | `Dialog_NewStoryDialog_2_1` | 1 |
   | 2 | `Dialog_NewStoryDialog_2_2` | 0 |
   | 3 | `Dialog_NewStoryDialog_2_3` | 1 |
   | 4 | `Dialog_NewStoryDialog_2_4` | 0 |
   | 5 | `Dialog_NewStoryDialog_2_6` | 1 |
   | 6 | `Dialog_NewStoryDialog_2_7` | 0 |
   | 7 | `Dialog_NewStoryDialog_2_8` | 1 |

   La clé `Dialog_NewStoryDialog_2_5` est absente du bloc (déjà noté en
   [84](84-suite-dialogue.md)). Puis `006f3dfc(&UI+0x3a8, 0)` à `0x3e85f8`.
7. Queue commune à ELF `0x3f6a98` : si `UI+0x17f2 == 0`, appelle
   `0050b734(UI, niveau, 0)` (ELF `0x40b734`, args `x0=UI`, `w1=niveau`,
   `w2=0`).

Autres niveaux présents dans la table de `004e7784` : 2, 4, 6, 9, 11,
`0x2b`, `0x32`, `0xe`, `0x14`, `0x15`, `0x19`, `0x1e`, `0x20`, `0x22`.
Le lot n'implémente que le cas 2.

## 6. `0050b734` et drapeaux voisins

`0050b734` (ELF `0x40b734`) lit `UI+0x4c0` (joueur), les champs `+0x274`,
`+0x2e4`, `+0x2e8`, `+0x35b`, `+0x360`, et des réglages `0x142`, `0x143`,
`0x323`. Il incrémente `player+0x2e4` ; quand `(player+0x2e4) %
   (w23 + 1) == 0`, il remet `player+0x2e4 = 0`, incrémente
  `player+0x2e8`, et pose le bit 0 de `UI+0x8e0`. La sémantique de ces
  compteurs et de `UI+0x17f2` reste à préciser (proposition UNKNOWNS).

`UI+0xb34` est écrit à 1 par `005269b8` (ELF `0x426b6c`), juste avant un
appel `00510318(UI, 0x96809800, 1)` qui ajoute une XP massive et déclenche
la montée de niveau ; il est remis à 0 aux ELF `0x388628`, `0x458f44`,
`0x45955c`, `0x5a1b98`. Il sert vraisemblablement à sauter les dialogues
de niveau lors de cette progression forcée, mais son rôle exact n'est pas
prouvé (proposition UNKNOWNS). Sur le profil standard, il vaut 0.

`00510318` réinitialise aussi `UI+0xa00 = 0x5dc` et pose le bit 0 de
`UI+0x8e0`. `UI+0x11ff7` n'est écrit qu'à cet endroit (montée de niveau
après sortie de file armée) dans les exports examinés ; sa lecture et son
effet visuel ne sont pas établis.

## 7. Limites et points non vérifiés

- La valeur du bit 1 de `UI+0xcd1` sur un profil neuf n'est pas vérifiée :
  c'est une condition nécessaire de l'appel `004aca24`. Si ce bit est nul,
  la branche d'XP de sortie ne s'exécute pas dans l'état observé.
- Le résultat de `004b5114` (sauvegarde) sur le profil standard dépend de
  `006c9aa4(...,"Breeding1")` et de `UI+0xaba`, non vérifiés ici.
- `UI+0x17f2`, `UI+0xb34`, `player+0x2e4/+0x2e8` et `UI+0x11ff7` n'ont pas
  de sémantique complète établie.
- Aucune comparaison visuelle n'a été faite dans ce lot : apparition des
  deux occupants, orientation, effets de pose et raccords du sol restent
  U030 non validés.
