# 226 — Empreintes du panneau 6 et achat du deuxième bébé

Retour du propriétaire (1er janvier 2027, problème F) :
« le nombre d'empreintes reste bloqué à 1 » et « l'achat du deuxième bébé
paresseux ne marche pas depuis l'interface ».

Sources : table `19_006` du cache privé, `24_004` (planche des empreintes),
dump `~/tmp/reborn-exports/all.txt` (`FUN_005e0850`, `FUN_004e1838`) et
`libiceage.so` (adresses image = Ghidra − 0x100000, hors dépôt).

## 1. Les empreintes : fiche 9, frame `+0xec + 92`

`FUN_0055e500` (rendu d'un panneau) dessine la fiche 9 de `19_006`
(`(1, 11, 478, 365, 25, 4, 95, …)` : sprite 4 → `24_004`, frame 95 dans la
table). La frame réelle n'est pas celle de la table : `FUN_005e0850`, cas 6
(P6), l'écrase à l'ouverture du panneau, quand `UI+0x710` est l'objet
sélectionné :

| Ligne décompilée (`FUN_005e0850`) | Effet |
|---|---|
| `sVar12 = *(short *)(*(long *)(param_1 + 0x710) + 0xec);` | nombre d'animaux de l'habitat |
| `*(short *)(… + 0x48) + 0xc) = sVar12 + 0x5c;` | fiche 9 (0x48 = 9 × 8) : frame = `+0xec` + 92 |
| `if ((sVar12 < 4) \|\| …) uVar36 = 0x47;` puis `… + 8) + 0xc) = uVar36;` | fiche 1 (fond) : frame 71 tant que `+0xec < 4` (72 si `UI+0x11fe8`, monde dino) |
| `if (sVar12 == 4) { … + 0x18) + 0xc) = 0x30; … + 0x28) = 0x34; }` | fiche 3 : frame 48 et contre-frame 52 pour une famille complète |

Contenu des frames de `24_004` (déduit des modules, `24_004.bin`) :

| Frame | Modules | Empreintes |
|---|---|---|
| 93 | 4 vides (m90–m93) + m83 | 1 |
| 94 | + m87 | 2 |
| 95 | + m88 | 3 |
| 96 | + m89 | 4 |

Le client dessinait `93` en dur : le compteur restait donc à une empreinte.
`companion.rs` calcule maintenant `paw_frame(state) = state + 92` avec
`state = self.selection_state` (déjà posé par `set_selection_state` depuis
`self.members`, la valeur `+0xec`). Test `paw_frame_follows_the_habitat_animal_count`.

## 2. L'achat du bébé hors tutoriel

`FUN_004e1838` est le gestionnaire du clic sur la fiche 3 de P6 ; il est
appelé depuis `FUN_005e0850` sans condition de tutoriel. Il lit `+0xec` :

- `== 1` (`bVar3`) ou un nid libre (`00643ad8`, `+0xc0 == 1`) : continue,
- `== 4` : autre branche (famille complète),
- puis prix (`00668864`, `0049ab18` clé `+0xec`, `0049ac34`), solde, et
  `004e2368` qui demande P30 (`004cc148`).

Le client n'appelait cette suite que dans l'état de guidage
(`guide6 == GUIDE6_PANEL`) : après la fin du tutoriel, le clic sur la fiche 3
tombait dans le vide. `hud.rs` ajoute `habitat_buy_click` (guide6 nul, hors
`Stage::AnimalPanel`, fiche 3) qui ouvre P30 dans le tiroir
(`DrawerPage::Nursery`, `004cc148`). Test
`habitat_buy_click_opens_the_nursery_outside_the_tutorial`.

`004e2fc8`, appelée par `004e2368`, cherche un nid libre (`FUN_00643ad8`,
`+0xc0 == 1`) :

- **nid libre** : le prix est débité (`008087d0`) et le bébé est posé dans ce
  nid (`00670858`) **avant** l'ouverture de P30 ; l'œuf en ponte (état 0 du
  nid, timers `parent_a`/`parent_b`) est donc visible dès l'ouverture ;
- **aucun nid libre** (`bVar2`) : `006f36cc` affiche `MessageBreedingMenu_Full`
  (« Aucun nid n'est disponible. Tu dois en débloquer un avant de pouvoir
  obtenir un autre bébé ! »), sans débit.

Le client range ce cas dans `free_nursery::Dialog::Full`, dessiné en panneau
court (`notice`, zone 21 du confirmateur `006f36cc`, 006f4ae8) ; sinon il
appelle `adopt_baby` puis ouvre `DrawerPage::Nursery`. Tests
`a_full_nursery_shows_the_message_instead_of_the_adoption` (`nursery_full`) et
`probe_nursery_opens_with_first_egg_and_charges_once` (ignoré, cache privé :
le clic hors tutoriel pose l'œuf, débite et ouvre P30 ; trois nids pris →
`Dialog::Full`, aucun débit).

## 3. Le libellé de la fiche 12 (états 2/3) : « Bébé : »

Désassemblage de `00573104` (ELF 0x473104) : `ldrsh w8, [x8, #0xec]` puis
`sub w9, w8, #2 / cmp w9, #2 / b.lo 0x489bd4` (états 2 et 3). Cette branche
lit le nom localisé du modèle et le passe à `0073b5fc`/`00670618`, puis
`00670738`, et retient, dans l'ordre :

| Site (ELF) | Clé chargée | Valeur FR |
|---|---|---|
| 0x49f164 | `MessageContextButtonBabyReady` | « Bébé prêt » |
| 0x4b9930 | `MessageContextButtonBabyRecover` | « Récupérer bébé » |
| 0x4b98c0 | `MessageContextButtonBabyBreedInProg` | « Élevage en cours » |
| 0x4b99a4 | `MessageContextButtonComplete` | « Bébé : » |

La composition finale (`0x4b99f4`, `0072ea74`) ne porte que
`MessageContextButtonComplete` : le libellé de l'état 2/3 sans nid à
signaler est donc **« Bébé : »** (EN « Baby: »), pas le nom de l'espèce.
`companion::action_label` renvoie maintenant `MessageContextButtonComplete`
(`Panel::complete`, déjà chargé) aux états 2/3 ; le titre (fiche 10) garde le
nom localisé de l'espèce.

## 4. Ce qui reste ouvert
- **Image du bébé** : `48_000` (planche de `ani_sloth`) n'a que 4 animations,
  toutes l'adulte ; aucune animation « bébé » n'a été trouvée pour ce modèle.
  → `UNKNOWNS`.
- Frame du fond (fiche 1) quand `+0xec == 4` : `*(undefined4 *)(lVar31 + 0x3c)`
  dépend d'un objet non résolu. → `UNKNOWNS`.
