# Relais · lot `interface-animaux` (problème F)

## Fait

1. **Empreintes de P6** : la fiche 9 reçoit la frame `+0xec + 92` (`005e0850`
   cas 6) au lieu de 93 en dur ; les frames 93..96 de `24_004` portent 1 à 4
   empreintes. `companion.rs::paw_frame`, test
   `paw_frame_follows_the_habitat_animal_count`.
2. **Achat du deuxième bébé** : le clic sur la fiche 3 de P6 n'était traité
   que dans l'état de guidage (`guide6 == GUIDE6_PANEL`). `hud.rs` ajoute
   `habitat_buy_click` (hors tutoriel, hors `Stage::AnimalPanel`, fiche 3),
   qui ouvre P30 dans le tiroir (`004e2368` → `004cc148`). Le clic n'encaisse
   pas : `004e2fc8` cherche un nid libre et affiche sinon `006f36cc` avec
   `MessageBreedingMenu_Full` (`free_nursery::Dialog::Full`, panneau court
   `notice`). L'achat reste sur le nid de P30 (`004e2bd0`). Tests
   `habitat_buy_click_opens_the_nursery_outside_the_tutorial` et
   `a_full_nursery_shows_the_message_instead_of_the_adoption`.

## Non résolu (UNKNOWNS à ajouter à la liste partagée)

- **U-L1 — Libellé « Bébé … » du panneau 6** : la fiche 12 en état 2/3 lit le
  nom localisé du modèle (`ElementName_Ani_Sloth` = « Paresseux ») et bifurque
  sur `MessageContextButtonBabyReady` / `…BreedInProg` / `…Recover` ; l'état 4
  compose `MessageContextButtonChangeHabitat` + ` \[%i]`. Aucune clé `.LANG`
  de `22.pak_001` ne donne « Bébé paresseux ». Quel libellé exact l'original
  affiche-t-il dans cet état, et par quelle clé ?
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
