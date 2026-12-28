# Checklist — HUD du village, placement et popups

Source : [research/30-interface-1to1.md](../../../research/30-interface-1to1.md)
§4, §5, §7 ; captures originales `iav_screen*.png` 938×522 et capture V3
`client/02-village.png` 1280×720 (locales).

## Écrans attendus

- [ ] **HUD village** : barre supérieure, badges/boutons, bandeau objectifs.
- [ ] **Projection isométrique** du village (terrain, bâtiments, animaux,
      arbres).
- [ ] **Bulles de collecte** flottantes au-dessus des entités.
- [ ] **Placement** d'objet (curseur, prévisualisation, validation,
      annulation).
- [ ] **Popups** de récompense/collecte/dialogue.

## Éléments d'interface (mesures de capture, recherche/30 §5)

Confiance moyenne (mesures sur 938×522, ±2 px). Le client projette ces
boîtes par `sx = w/938`, `sy = h/522` : vérifier la conservation du ratio
dans la fenêtre testée.

| Élément | Boîte référence (px) | Case |
|---|---|---|
| Barre supérieure bleue (nom, VIP, coffres) | `83,0–777,44` | [ ] |
| Pastille VIP violette | `282,7–400,37` | [ ] |
| Badge de niveau | `65,439–96,469` | [ ] |
| Bouton GOALS (hexagone orange) | `14,442–83,511` | [ ] |
| Bouton STUFF (hexagone bleu) | `854,458–923,508` | [ ] |
| Bulles orange (collecte animal/bâtiment) | ex. `391,75–450,146` | [ ] |
| Bulles bleues (pièce/gland) | ex. `438,192–476,229` | [ ] |

- [ ] Coin haut gauche : niveau + pseudo ; centre : VIP, avatar, pièces,
      glands ; coin haut droit : accès social ; bas gauche : GOALS ; bas droit :
      STUFF.
- [ ] Nom du joueur, compteurs pièces/glands, libellés GOALS/STUFF rendus
      avec la police d'origine (atlas `1_000`, recherche/30 §8).
- [ ] Bulles positionnées sur la projection isométrique de l'entité, hors
      barre fixe.
- [ ] Aucun chevauchement texte/barre basse (écart P1 V3).
- [ ] Aucun libellé de diagnostic/débug dans la zone de capture.

## Clés `.LANG`

| Rôle | Clé | Section | Confiance |
|---|---|---|---|
| Objectifs | `MessageHUD_Quest` | 291 | élevée |
| Stuff | `MessageHUD_Tools` | 292 | élevée |
| Boutique | `MessageHUD_Tools_Shop` | 293 | élevée |
| Social | `MessageHUD_Tools_Social` | 294 | élevée |
| Collections | `MessageHUD_Tools_Collection` | 295 | élevée |
| Menu | `MessageHUD_Tools_Menu` | 296 | élevée |
| Élevage | `MessageHUD_Tools_Breeding` | 298 | élevée |
| Personnaliser | `MessageHUD_Tools_Customize` | 299 | élevée |
| Nom | `MessageHUD_Name` | 290 | élevée |
| Notifications | `MessageHUD_*` notifications | 190–191 | élevée |

Vérifier le rendu Unicode (accents repliés, glyphes non mappés `1_000` :
recherche/30 §8, recherche/25-glyph-mapping.md).

## Tables et sons

- Tables : `21_001` (éléments et sons d'entité), `21_002` (boutique),
  `21_004` (quêtes), `21_013` (PNJ). Confiance élevée sur l'existence.
- Sons :
  - `sfx_ui_select` sur sélection d'entité (146 sites, contexte moyen) ;
  - `sfx_ui_click_coin` / `sfx_ui_click_food` sur compteurs ;
  - `sfx_ui_coin_collected` à la collecte (`FUN_006d8e7c`, …) ;
  - `sfx_character_popup` pour PNJ/dialogue (`FUN_00533460`) ;
  - `sfx_ui_quest_new`/`_update`/`_complete` (`FUN_005e0850`, …) ;
  - `sfx_achievement` (`0x59a310`) ;
  - `sfx_ui_expand` / `sfx_ui_retract` (déplier/replier) ;
  - `sfx_ui_place_building` (`FUN_004dcfd0`) ;
  - ambiances : `sfx_amb_tundra_close` (boucle, choix client actuel à
    confirmer), musique `m_map_1` (boucle, choix client actuel).
- Confiance élevée sur les xréfs, moyenne sur chaque déclencheur exact.

## Transitions

- [ ] Apparition/disparition des bulles et popups : vérifier fondu/échelle
      attendus par capture vidéo (aucun timing lu dans le binaire).
- [ ] Ouverture d'un panneau depuis le HUD : `sfx_ui_open` (ou son
      spécifique) et retour `sfx_ui_back` ; `sfx_ui_denied` si bloqué
      (`FUN_0049e844`).
- [ ] Placements/déplacements : son de pose et éventuel refus
      (`sfx_ui_denied`).

## Actions de test

| Action | Effet attendu |
|---|---|
| `C` (collecter) | récompense créditée, son de collecte, MàJ compteur/quête |
| `X` (vendre) | remboursement, `sfx_ui_sell`, objet retiré |
| Flèches + clic | curseur de placement, pose ou refus (occupation/solde) |
| Survol/clic entité | `sfx_ui_select`, popup éventuel |
| Attendre sans action | aucune animation du HUD, pas de dérive de position |

## Scénario H2

```json
{
  "defaults": {"threshold": 0, "max_diff_ratio": 0.0, "crop": null},
  "scenarios": [
    {
      "name": "village_hud",
      "original": "orig/village-hud-938x522.png",
      "reborn": "client/village-hud-938x522.png",
      "crop": [0, 0, 938, 120]
    },
    {
      "name": "village_goals_stuff",
      "original": "orig/village-hud-938x522.png",
      "reborn": "client/village-hud-938x522.png",
      "crop": [0, 420, 938, 102]
    }
  ]
}
```

La zone centrale (village animé) doit être recadrée ou figée (profil sans
sauvegarde, caméra fixe) avant comparaison.

## Critères de réussite

- [ ] Paires original/Reborn de même résolution et même état ; seuil strict
      passe sur les zones fixes (barre supérieure, GOALS/STUFF, badges).
- [ ] Boîtes HUD conformes aux mesures §5 à ±2 px (ou constantes natives si
      extraites ultérieurement).
- [ ] Sons de collecte/sélection/pose/refus cohérents avec la table ci-dessus.
- [ ] Écarts V3 P0/P1 (formes de remplacement, débordement barre basse)
      résolus ou actés.

## Limites et points à confirmer

- Positions = mesures de capture 938×522, pas les constantes natives
  (recherche/30 §2, §9).
- Déclencheurs de sons interprétés (bloc UI non décompilé).
- Aucune capture de référence pour le placement et les popups.

## Exécution V9 (26 décembre 2026, base `e07c9e3`, R7 intégrée)

Captures locales : `~/iav-validation/post-r7/captures/02-village.png`,
`11-village-938x522.png`, `16-village-1280.png` ; H2
`~/iav-validation/rapport-post-r7.json`.

- [x] Glyphes sains : 0 pixel magenta (5 713 en V5 à 938×522).
- [ ] H2 de référence à 938×522 (seuils stricts, `fail`) : plein 96,950 %
      (MAE 63,28 ; V5 67,61), haut 97,014 % (MAE 69,58 ; V5 90,54), bas
      97,219 % (MAE 92,13 ; V5 91,72), XP 96,923 % (MAE 63,25 ; V5 67,35).
- [~] Barre/plaquettes/icônes originales R7 et sprites GOALS/STUFF branchés ;
      VIP, avatar, social et bulles d'origine toujours absents/partiels.
- [ ] Barre basse 58 px recouvrant GOALS/STUFF et ligne boutique tronquée à
      1280×720 et 938×522 ; libellés `[P]`, `[O]`, `[C]`, identifiant
      `ani_aardvark` et aide clavier visibles.
- [x] Prix boutique : les entrées bloquées affichent « verrouille: niveau X
      requis (vous: 1) » au lieu de `0` (réserve : repli `unwrap_or(0)`).
- Détail : [rapport-v9.md](rapport-v9.md), §P0 3 et §P1 7-8.
