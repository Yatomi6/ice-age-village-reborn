# 134 · L'aperçu de l'habitat n'existe qu'aux étapes de pose

Régression du lot `v1-superposition` (commit `1fe3dae`) : l'habitat du
paresseux apparaissait dès le début du tutoriel. La cause est dans le client,
pas dans le binaire : l'entrée de l'habitat a été déplacée dans la liste
triée (`ordered`) et le dessin la parcourt donc à toutes les étapes, alors
qu'avant `1fe3dae` le dessin la chaînait par `ordered.chain(extra)` — `extra`
n'étant rempli que pour les étapes de pose.

## Ce que dit le binaire

1. **`00714304`** (aperçu, vtable `019341a0`) : constructeur, aucun drapeau de
   visibilité. Il appelle `0073b144(…, 6)` puis `0073b5fc`, lit
   `modèle+0x13a`/`+0x13c` (inversés si `+0xf1 == 1`) et pose
   `+0x288`/`+0x28c`. Appelée par `00498d84`, **`004d5a1c`**, `006f0a28`,
   `00880fac`.
2. **`00709928`** (habitat arrivé, vtable `01933b30`) : constructeur, aucun
   drapeau non plus (`0070ee54`, `0070fa8c`, `00486d00`/`004929b8(…, 0x53)`).
   Appelée par `00497af4` et `0049814c`.
3. **La condition n'est donc pas dans l'objet, elle est dans son entrée dans
   la liste.** L'objet n'existe dans la couche 0 que pendant l'état du panneau
   qui l'a créé : `004d5a1c` (panneau, `00497fc8` insère l'aperçu à
   `004d68c0..004d6997` après `00714304` puis `0073c23c`, et le mémorise en
   `panneau+0x468`) ; le destructeur `0073b398`/`0070998c` le retire. Hors de
   ces états, il n'y a rien à dessiner : ce n'est pas un test par image.
4. **Les étapes concernées** sont donc celles où le panneau tient l'objet, et
   ce sont exactement celles que le client chaînait avant `1fe3dae` :
   `Placement`, `HabitatDelay(_)`, `Animal`, `AnimalPanel`, `AnimalUpdate`,
   `AnimalDelay(_)`, `Exhausted`. Au-delà, la liste `extra` était vide.

## Correctif

`crates/reborn-app/src/loading/village.rs` :

- `habitat_stage(stage)` : les sept étapes ci-dessus (même liste que l'ancien
  `extra`, une seule fois dans le fichier ; `draw` s'en sert aussi pour
  `extra`).
- `drawn(stage, residents)` : un objet de la liste triée est dessiné, sauf
  l'entrée d'habitat (`Placement::residents`, `00714304`/`00709928`) hors de
  ces étapes. La boucle de `draw` l'utilise en `continue` **avant** le calcul
  du pivot : l'entrée reste dans `objects`/`keys`, donc dans le tri, et un
  marcheur continue de passer devant ou derrière elle selon sa clé
  (`0073dd6c`, `0073b304`, moitié d'empreinte `0073d0ec`).
- Les occupants et l'effet (`0070c830`, `0070b34c`) restent attachés à
  l'entrée : `if obj.residents { draw_residents(..) }` ne peut plus s'exécuter
  hors des étapes de pose, l'entrée étant déjà filtrée.

## Test déterministe

`loading::village::tests::the_habitat_preview_is_not_drawn_before_placement` :
`drawn` est faux pour l'habitat à `Tools`, `Shop`, `Market`, `OutsideCases`
(et vrai pour un objet ordinaire), vrai à `Placement`, `HabitatDelay(0)`,
`Animal`, `AnimalPanel`, `AnimalUpdate`, `AnimalDelay(0)`, `Exhausted` ; puis
une insertion triée réelle (marcheur `0x03084001`, habitat `0x030b4000`)
montre que l'entrée reste dans la liste tout en n'étant pas dessinée au début.

## Limites

- Aucune vérification visuelle (consigne) : le propriétaire juge l'écran.
- L'état exact du panneau dans `004d5a1c` (machine d'état de 10 348 octets,
  comparaisons `uVar8 != 4` / `!= 3`) n'a pas été déroulé jusqu'à la table des
  états : on garde la liste d'étapes déjà sourcée par les lots précédents,
  qui est celle du client avant la régression.
