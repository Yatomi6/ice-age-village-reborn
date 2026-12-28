# Checklist — collections

Source : [research/30-interface-1to1.md](../../../research/30-interface-1to1.md)
§4, §7 ; recherche/14 ; captures V3 `client/04-collections.png` (locale).

## Écrans attendus

- [ ] **Panneau COLLECTIONS** : liste des 32 collections avec compteurs.
- [ ] **Détail d'une collection** : description, 4 animaux, palier,
      récompense, bonus.
- [ ] **Collection complète** : popup/titre `MessageCollection_Complete_Title`,
      boutons OK et partage.
- [ ] **Élément verrouillé** (`MessageCollectionItemLocked`).

## Éléments d'interface

- [ ] Titre `MessageCollection_Title`, description `_Desc`.
- [ ] Barre/case de progression par collection (0/4, etc.) et récompense.
- [ ] État verrouillé lisible pour les éléments non collectés.
- [ ] Popup de complétion : titre, récompense, `_Button_OK`, `_Button_Share`.
- [ ] Panneau ne recouvre ni OBJECTIFS ni barre basse de façon illisible
      (écart P1 V3) ; textes non débordants.
- [ ] Aucun libellé de diagnostic (`[O]`).

## Clés `.LANG`

- Familles `MessageCollection_*` (7) et `Collection_*` (80), §4 ; confiance
  élevée sur l'existence.
- Exemples : `MessageCollection_Title` (249),
  `MessageCollection_Complete_Title` (250), `MessageCollection_Desc` (251),
  `MessageCollection_Reward` (252), `_Button_OK` (253), `_Button_Share`
  (254), `MessageCollectionItemLocked` (633) ;
  `Collection_Collect_01_Name`…`_Desc` (0…63).
- Bandeau HUD : `MessageHUD_Tools_Collection` (295).

## Tables et sons

- Tables : `21_012` (32 collections : nom, description, 4 animaux, palier,
  récompense, bonus, id), `21_005` (37 succès), sauvegardes
  `IceAgeCollections`, `IceAgeNewAchievements`. Confiance élevée.
- Sons :
  - `sfx_ui_collection_complete` (`FUN_0048d62c`, `0x48fea8`) ;
  - `sfx_ui_star_collected` (`FUN_006d8e7c`, `FUN_007207f4`) ;
  - `sfx_ui_coin_collected` ;
  - `sfx_achievement` (`0x59a310`) ;
  - `sfx_ui_family_complete` ;
  - ouverture/fermeture : `sfx_ui_open`/`sfx_ui_close`.

## Transitions

- [ ] Fondu + glissement 40 px à l'ouverture/fermeture (`Fade`,
      `UI_TRANSITION_SECS = 0.22 s` provisoire, confiance basse).
      Comparer la durée et l'amplitude sur capture vidéo Android.
- [ ] Sons `sfx_ui_open`/`sfx_ui_close` à l'ouverture/fermeture.
- [ ] Retour : `sfx_ui_back` (pas de tonalité de refus attendue ici).

## Actions de test

| Action | Effet attendu |
|---|---|
| Ouvrir les collections (`O`) | 32 entrées, `sfx_ui_open`, fondu |
| Sélectionner une collection | détail, `sfx_ui_select` |
| Collection verrouillée | `MessageCollectionItemLocked` |
| Compléter une collection | popup, récompense créditée, `sfx_ui_collection_complete` |
| Partager (`_Button_Share`) | action de partage (ou repli documenté) |
| Fermer (`O` ou retour) | `sfx_ui_close`, fondu inverse |

## Scénario H2

```json
{
  "name": "collections",
  "original": "orig/04-collections.png",
  "reborn": "client/04-collections.png",
  "threshold": 0, "max_diff_ratio": 0.0
}
```

Capturer aussi le détail d'une collection et le popup de complétion.

## Critères de réussite

- [ ] Paires original/Reborn de même résolution et même sauvegarde ;
      seuil strict passe (ou relâchement justifié).
- [ ] 32 collections listées avec compteurs correspondant à
      `IceAgeCollections` / `21_012`.
- [ ] Popup de complétion et récompense conformes ; son vérifié.
- [ ] Plus de débordement ni de recouvrement illisible (écart P1 V3).

## Limites et points à confirmer

- Aucune capture de référence ; positions natives inconnues
  (recherche/30 §2).
- Durée/amplitude du fondu provisoires.
- Action de partage non observée dans le client.
