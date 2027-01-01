# Déplacement d'une décoration : zone d'influence et bulles de bonus (point E)

Branche `agent/deco-zone-bonus`, 1er janvier 2027, base `e075a53`.
Tâche partagée `task-4`. Sources : dump `~/tmp/reborn-exports/all.txt`,
désassemblage ARM64 de `libiceage.so` (adresse Ghidra = ELF + `0x100000`),
tables et `.LANG` du cache privé.

## Sources (établies)

- **Aperçu** : `004ddc94` (bouton P7/5 « Déplacer ») → `006f0a28` crée un
  objet d'aperçu par `00714304` (vtable `019341a0`) et masque l'original.
  La classe des objets posés a une autre vtable (`01934b00`), dont le slot
  `+0x68` de la zone est vide (`ret`).
- **Zone d'influence** : slot virtuel `+0x68` de l'aperçu = `00714a00`.
  Conditions : objet visible (`+0x2a0 == 0`), modèle `type 2`,
  `ints[7] != 0` (`+0x104`) et pose valide (slot `+0xb8` = `0071538c`, test
  grille `0065d178`). Appel :
  `0065c36c(alpha 0,2, renderer, x−3, y−3, +0x288+6, +0x28c+6, 0x29adff, 5)`.
  `0065c36c` projette les quatre coins en isométrique et remplit cinq fois
  le quadrilatère, décalé de 1 px en x à chaque passe (`param_8 = 5`), avec
  alpha `0,2` (`0x33`). La constante alpha `0.2f` est en `0x155871c`.
- **Bulles** : slot virtuel `+0x70` de l'aperçu = `00714b4c`. Pour chaque
  bâtiment receveur (`type < 2`, ou `type == 3` sous-type `0`, `7` ou `9`)
  dont l'empreinte chevauche l'aura (`008696e4`, `008696fc`, marge 3,
  largeur `model+0x13c`, hauteur `model+0x13a`) : valeur = `objet+0x27c`
  (bonus cumulé), plus `ints[7]` de la décoration si `objet+0x2a5 == 0`.
  `0073e7a0` (appelé au début du déplacement) pose `+0x2a5 = 1` pour les
  bâtiments de l'aura d'origine ; `00499c54` remet `+0x2a5` à zéro à chaque
  recalcul et n'est pas rappelé pendant le glissement. Le total affiché est
  donc le bonus cumulé du bâtiment **à la position proposée** (toutes
  décorations comprises).
- **Texte** : clé `.LANG` `MessageBuilding_Bonus` : EN
  `Bonus:\n+%i%%`, FR `Bonus :\n+ %i %%`. Police `0x51b` = atlas `1_001`
  (mapping `1_000`, comme la barre du haut) ; ombre noire (palette `0xC`)
  alpha `0x55` décalée de `(+1,+1)`, puis blanc (palette `0`) alpha `0xFF` ;
  centrage 3. Position du brouillon : ancrée sur la position écran du
  bâtiment (`+0x264/+0x268`), `y = +0x268 + rect.y × facteur × DAT_019ac320
  × UI+0x11e50 − 2 × hauteur de police`. `DAT_019860d0` vaut `1,0` pour une
  fenêtre ≤ 2047 px (commentaire `SHOP_CENTER` de `village.rs`).
- **Portée** : la même classe d'aperçu sert à la pose P19/P13 (`004d5a1c`,
  `00498d84`) : zone et bulles y apparaissent aussi dans le binaire.

## Implémentation

- `crates/reborn-app/src/loading/movement.rs` :
  - `deco_aura` / `deco_auras` / `deco_bonus_for` / `zone_bonus_targets` :
    construction d'aura, cibles receveuses, cumul, formatage `.LANG` ;
  - `bonus_for` corrigé : il passait `(r.height, r.width)` en
    `(width, height)`, ce qui transposait l'aura et la cible. L'étendue x
    est `rect.width` (`model.height`, `modèle+0x13c`) et l'étendue y
    `rect.height` (`model.width`, `modèle+0x13a`), comme `00499c54` et
    `00714a00` ;
  - `moving_deco_aura`, `deco_zone_bonuses`, `moving_deco_valid` sur
    `Projection` (couvrent le déplacement et la pose d'un aperçu `Edit::Moving`) ;
  - tests : `decoration_aura_uses_the_world_footprint_axes`,
    `zone_bonus_targets_are_receivers_summed_with_all_decorations`,
    `building_bonus_text_fills_the_lang_template` ;
  - capture ignorée : `deco_zone_journey`.
- `crates/reborn-app/src/loading/village.rs` :
  - `BonusFace` / `load_bonus_face` (`1_001`, mapping transmis par
    `LoadingScreen::load`) ;
  - `Projection::load` reçoit le gabarit `.LANG` et le mapping ;
  - `draw_deco_zone` au moment du losange d'empreinte (5 passes, `#29adff`
    alpha 0,2) ; `draw_deco_bubbles` après le monde (ombre + texte blanc) ;
  - aucune zone ni bulle pour un habitat ou une attraction.
- `crates/reborn-app/src/loading.rs` : un seul appel adapté,
  `Projection::load(cache, true, &saved_plots, lang.get("MessageBuilding_Bonus"), mapping.as_deref())`.

## Vérifications

- `cargo test --locked -p reborn-app` (target partagé, `CARGO_BUILD_JOBS=2`) :
  **313 réussites, 32 ignorés, 0 échec** (dont les 3 tests unitaires
  ci-dessus).
- Capture : `REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh
  REBORN_TEST_CAPTURE=/home/yatomi/code/perso/ice-age-village-reborn/target/deco-capture
  cargo test --locked -p reborn-app deco_zone_journey -- --ignored --nocapture`
  (écran Xvnc :98, GLX avec Mesa forcé).
  Le décor `env_road` (#1) est déplacé près de `fun_stonedrawingwall` (#150) ;
  `deco_zone_bonuses` rend `[(150, 16)]` ; la capture
  `target/deco-capture/deco-zone.png` (hors dépôt) montre le losange bleu et
  la bulle « Bonus : / + 16 % ».

## Limites et UNKNOWNS à reporter

1. **Rotation** : la zone dessinée suit l'empreinte orientée
   (`+0x288/+0x28c`), alors que l'aura de bonus de `00499c54`/`00714b4c`
   utilise toujours `model+0x13c/+0x13a` (non tourné). Le client calcule
   aujourd'hui les deux avec l'empreinte orientée : divergence possible pour
   un décor non carré tourné.
2. **VIP** : pour un bâtiment hors aura d'origine, le binaire ajoute le
   bonus brut (`+0x104`) sans `DecoBonus_Increase`, alors que `+0x27c` d'un
   bâtiment déjà couvert l'inclut. Le profil client n'a pas de VIP ; à
   trancher si le VIP est implémenté.
3. **Ordre de dessin** : la zone est peinte au moment du losange de
   l'empreinte (slot `+0x68`), les bulles après le monde. L'ordre exact par
   rapport aux sprites n'est pas prouvé par une trace.
4. **Alignement vertical de la bulle** : formule sourcée mais aucune capture
   de l'original pendant un glisser de décoration n'a été trouvée ; la
   largeur `150 × DAT_019860d0` n'est pas appliquée (textes courts). Le
   centrage multi-ligne de `0053f4d4`/`0053f500` reste à confirmer.
5. **Changement de langue en cours de partie** : le gabarit
   `MessageBuilding_Bonus` est chargé au démarrage avec le reste de la
   projection, alors que le HUD recharge sa langue via `apply_menu_language`.
   Sans modification de `hud.rs`, la bulle garde la langue du lancement.
6. **Pose depuis la boutique/inventaire** : elle passe par le même
   `Edit::Moving` et affiche donc zone et bulles comme l'original ; non
   capturée séparément.
7. Le clamp `UI+0x11e78` de `00499c54` reste non reproduit (déjà noté en
   `research/238`).

## Lancer

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
