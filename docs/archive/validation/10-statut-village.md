# Checklist — statut du village, nom du village et social

Source : [research/30-interface-1to1.md](../../../research/30-interface-1to1.md)
§4, §7.

## Écrans attendus

- [ ] **Statut du village** (`MessageVillageStatus_*`).
- [ ] **Nom du village** (`MessageVillageName_*`).
- [ ] **Social / amis / voisins** (`MessageHUD_Tools_Social`, éventuels
      panneaux d'amis).

## Éléments d'interface

- [ ] Titre `MessageVillageStatus_Title` et catégories Animal, Safety,
      FunBuilding, Size, Reputation, Decoration (§4, sections 256–261).
- [ ] Valeurs/jauges de chaque catégorie cohérentes avec l'état du village.
- [ ] Écran de nom du village : champ de saisie, boutons valider/annuler.
- [ ] Panneau social : liste, visites/actions disponibles.
- [ ] Aucun libellé de diagnostic.

## Clés `.LANG`

- `MessageVillageStatus_*` (35 clés, §4 ; ex. `_Title` section 255,
  catégories 256–261).
- `MessageVillageName_*` (9 clés, §4).
- `MessageHUD_Tools_Social` (294), `Mainstore_category_amis` (5).
- Confiance élevée sur l'existence des familles, moyenne sur l'affichage
  exact par écran.

## Tables et sons

- Tables : `21_012` (collections), sauvegardes `IceAgeVillage`, `IceAgeMap`.
  Confiance élevée sur les formats décodés.
- Sons : `sfx_ui_open`, `sfx_ui_confirm`, `sfx_ui_close`, `sfx_ui_denied`,
  `sfx_ui_select`.

## Transitions

- [ ] Ouverture/fermeture des panneaux : `sfx_ui_open`/`sfx_ui_close`.
- [ ] Validation du nom : `sfx_ui_confirm` ; nom invalide/refusé :
      `sfx_ui_denied`.

## Actions de test

| Action | Effet attendu |
|---|---|
| Ouvrir le statut du village | catégories et valeurs affichées |
| Modifier le nom, valider | nom mis à jour dans la sauvegarde |
| Modifier le nom, annuler | nom inchangé, panneau fermé |
| Ouvrir le social | liste/état social affichés |
| Fermer | `sfx_ui_close`/`sfx_ui_back` |

## Scénario H2

```json
{
  "scenarios": [
    {"name": "statut_village", "original": "orig/10-statut-village.png", "reborn": "client/10-statut-village.png"},
    {"name": "nom_village", "original": "orig/10-nom-village.png", "reborn": "client/10-nom-village.png"}
  ]
}
```

## Critères de réussite

- [ ] Paires original/Reborn de même résolution ; seuil strict passe (ou
      relâchement justifié).
- [ ] Catégories de statut conformes aux clés `.LANG` et à l'état du
      village.
- [ ] Nom du village persisté au format original.
- [ ] Sons de validation/refus vérifiés.

## Limites et points à confirmer

- Écrans absents du client actuel.
- Sémantique exacte des champs de `IceAgeVillage` et du panneau social non
  confirmée par capture ; aucun backend multijoueur (`server/` vide).
- Aucune capture de référence ; positions natives inconnues.

## Exécution V8 (26 décembre 2026, base `5710733`)

Captures locales : `~/iav-validation/restants/15-village.png`,
`20-deblocages.png` ; journal
`~/.local/state/reborn/agent/validation-restants/client.log`.

- [ ] Statut du village (`MessageVillageStatus_*`) : aucun panneau, aucune
      touche dans `main.rs` (P0) ; la page `VillageStatus` de
      `reborn-render::scenes` n'est pas branchée.
- [ ] Nom du village (`MessageVillageName_*`) : absent, aucune saisie possible
      (P0).
- [ ] Social (`MessageHUD_Tools_Social`) : absent du HUD ; `SOCIAL` n'apparaît
      que dans les paliers `21_018` du panneau `L` (P0).
- Détail et corrections : [rapport-v8.md](rapport-v8.md), §10 et §4.4.
