# Checklist — nurserie, élevage et familles

Source : [research/30-interface-1to1.md](../../../research/30-interface-1to1.md)
§4, §7 ; recherche/21, 22 (élevage, format de sauvegarde).

## Écrans attendus

- [ ] **Nurserie** : 3 emplacements (slot 0 libre, slots 1–2 verrouillés
      dans une sauvegarde neuve).
- [ ] **Fiche animal/emplacement** : état (libre, œuf, malade, prêt),
      minuterie/accélération, boutons.
- [ ] **Éclosion / résultat** (`MessageBreedingMenu_EggHatching_Success`).
- [ ] **Famille complète** et éventuel popup associé.

## Éléments d'interface

- [ ] Titre `MessageBreedingMenu_Title` et description `_Desc`.
- [ ] Infos `_Info1`/`_Info2` lisibles.
- [ ] Boutons `_Button_Breed`, `_Button_Unlock`, `_Button_Place`,
      `_Instant` avec état actif/inactif selon le slot et le solde.
- [ ] États d'échec : `_Full`, `_GotSick2` affichés correctement.
- [ ] Minuterie/œuf animé (si applicable) stabilisé pour la capture.
- [ ] Aucun libellé de diagnostic.

## Clés `.LANG`

Famille `MessageBreedingMenu_*` (29 clés, §4 ; confiance élevée) :

| Rôle | Clé | Section |
|---|---|---|
| Titre | `MessageBreedingMenu_Title` | 215 |
| Description | `MessageBreedingMenu_Desc` | 216 |
| Infos | `MessageBreedingMenu_Info1`, `_Info2` | 217–218 |
| Élever | `MessageBreedingMenu_Button_Breed` | 219 |
| Déverrouiller | `MessageBreedingMenu_Button_Unlock` | 220 |
| Placer | `MessageBreedingMenu_Button_Place` | 221 |
| Instantané | `MessageBreedingMenu_Instant` | 222 |
| Succès / plein / malade | `_EggHatching_Success`, `_Full`, `_GotSick2` | — |

Vérifier le repli éventuel sur les clés `MessageHUD_Tools_Breeding` (298).

## Tables et sons

- Tables : `21_001` (entités/animaux), sauvegarde `IceAgeBreeding`
  (format recherche/22). Confiance élevée sur les formats.
- Sons (xréfs élevées, contexte moyen) :
  - `sfx_egg_hatched_success` (`FUN_0048d62c`, `FUN_00680cdc`) ;
  - `sfx_ui_breeding_complete` (`FUN_0048d62c`, `FUN_0071d530`,
    `FUN_0066f1c8`) ;
  - `sfx_ui_animal_place` (`FUN_00709fec`) ;
  - `sfx_ui_animal_heal` (`FUN_00674e28`) ;
  - `sfx_ui_animal_abandon` (`FUN_0051ac24`) ;
  - `sfx_ui_animal_sick` (`FUN_0066f1c8`) ;
  - `sfx_ui_family_complete` (`FUN_0048d62c`, `FUN_005e0850`) ;
  - `sfx_ui_denied` (prérequis/solde).

## Transitions

- [ ] Ouverture/fermeture du panneau : `sfx_ui_open`/`sfx_ui_close`,
      `sfx_ui_back`.
- [ ] Résultat d'éclosion : popup/transition à relever par capture vidéo.
- [ ] Passage d'un emplacement à l'autre : sélection `sfx_ui_select`.

## Actions de test

| Action | Effet attendu |
|---|---|
| Ouvrir la nurserie | 3 emplacements, état de sauvegarde respecté |
| Élever (slots 1–2 verrouillés) | `_Button_Unlock` actif, accès correct |
| Élever dans le slot libre | œuf créé, minuterie, son associé |
| Accélérer (`_Instant`) | débit et état mis à jour ou refus (`sfx_ui_denied`) |
| Éclosion terminée | `sfx_egg_hatched_success`, `_EggHatching_Success` |
| Slot plein | `_Full` affiché, `sfx_ui_denied` |
| Animal malade | `_GotSick2`, `sfx_ui_animal_sick` |
| Placer / soigner / abandonner | sons et récompenses dédiés |
| Fermer | `sfx_ui_close`/`sfx_ui_back` |

## Scénario H2

```json
{
  "scenarios": [
    {"name": "nurserie_neuve", "original": "orig/05-nurserie-neuve.png", "reborn": "client/05-nurserie-neuve.png"},
    {"name": "nurserie_oeuf", "original": "orig/05-nurserie-oeuf.png", "reborn": "client/05-nurserie-oeuf.png"}
  ]
}
```

## Critères de réussite

- [ ] Paires original/Reborn de même résolution et même sauvegarde ;
      seuil strict passe (ou relâchement justifié).
- [ ] 3 emplacements avec états conformes à `IceAgeBreeding`.
- [ ] Tous les boutons et messages cités présents et localisés.
- [ ] Sons d'éclosion, naissance, placement, soin, abandon, maladie et
      famille complète vérifiés au journal.
- [ ] Écart V3 P0 (nurserie absente du client) résolu.

## Limites et points à confirmer

- Client actuel : aucune touche ni panneau nurserie (recherche/36 §2) ;
  checklist à exécuter après R3/ajout du panneau.
- Sens de `flag` et `timer_or_value` de `IceAgeBreeding` : confiance moyenne
  (board, tâche G1) ; ne pas figer d'attendu chiffré sans confirmation en jeu.
- Aucune capture de référence ; aucun timing de transition lu dans le
  binaire.
