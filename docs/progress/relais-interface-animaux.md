# Relais · lot `interface-animaux` (problème F)

## Fait

1. **Empreintes de P6** : la fiche 9 reçoit la frame `+0xec + 92` (`005e0850`
   cas 6) au lieu de 93 en dur ; les frames 93..96 de `24_004` portent 1 à 4
   empreintes. `companion.rs::paw_frame`, test
   `paw_frame_follows_the_habitat_animal_count`.
2. **Achat du deuxième bébé** : le clic sur la fiche 3 de P6 n'était traité
   que dans l'état de guidage (`guide6 == GUIDE6_PANEL`). `hud.rs` ajoute
   `habitat_buy_click` (hors tutoriel, hors `Stage::AnimalPanel`, fiche 3),
   qui ouvre P30 dans le tiroir (`004e2368` → `004cc148`). `004e2fc8` cherche
   un nid libre : s'il y en a un, le prix est débité et le bébé posé dans ce
   nid (`00670858`) avant l'ouverture, l'œuf en ponte est donc dans la
   nurserie ; sinon `006f36cc` affiche `MessageBreedingMenu_Full`
   (`free_nursery::Dialog::Full`, panneau court `notice`) sans débit. Tests
   `habitat_buy_click_opens_the_nursery_outside_the_tutorial`,
   `a_full_nursery_shows_the_message_instead_of_the_adoption` et le probe
   ignoré `probe_nursery_opens_with_first_egg_and_charges_once`.

3. **Libellé bébé (fiche 12, états 2/3)** : `00573104` (ELF 0x473104) bifurque
   sur `MessageContextButtonBabyReady` / `…BabyRecover` / `…BabyBreedInProg`,
   puis sur `MessageContextButtonComplete` (« Bébé : ») quand aucun nid n'est à
   signaler. `action_label` renvoie donc `MessageContextButtonComplete` aux
   états 2/3 ; le titre garde le nom d'espèce. Test
   `action_label_follows_habitat_state`.

## Non résolu (UNKNOWNS à ajouter à la liste partagée)

- **U-L1 — Libellé « Bébé … » (nom d'espèce du bébé)** : l'original affiche
  « Bébé : » seul; aucune clé `.LANG` ne donne « Bébé paresseux ». La
  composition attendue par le propriétaire reste à établir.
- **U-L2 — Image du bébé (P6 fiche 14 et carte de la boutique)** :
  `48_000` (planche de `ani_sloth`) n'a que 4 animations, toutes l'adulte ;
  aucune animation « bébé » trouvée pour ce modèle. Quelle planche/anim porte
  le bébé paresseux ?
- **U-L3 — Fond de P6 pour `+0xec == 4`** : `005e0850` y lit
  `*(undefined4 *)(lVar31 + 0x3c)` sur un objet non résolu ; la frame 71 de la
  fiche 1 reste donc utilisée.

## Vérifications

- `cargo test --locked -p reborn-app` : 227 réussis, 12 ignorés.
- Contrôle d'écran interrompu : le client reste à valider par le propriétaire
  (captures hors dépôt, écran virtuel).
