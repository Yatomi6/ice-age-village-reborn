# Checklist — VIP, achats IAP, bonus quotidien et événements

Source : [research/30-interface-1to1.md](../../research/30-interface-1to1.md)
§4, §7.

## Écrans attendus

- [ ] **VIP** : niveau, paliers Cuivre/Bronze/Argent/Or/Platine, avantages.
- [ ] **IAP** : achat en cours, annulé, terminé, échec de connexion,
      accès aux monnaies.
- [ ] **Bonus quotidien** (`MessageDaily*`) et **défi quotidien**.
- [ ] **Événements communautaires** (`MainComm*`, `MainLiveOps*`).

## Éléments d'interface

- [ ] Niveau VIP courant et progression vers le palier suivant.
- [ ] Liste d'avantages (`VIP_*`, `21_024`) et récompenses (`21_023`).
- [ ] Boutons d'achat/gestion de monnaies (`GoToCoin`, `GoToCash`,
      `FreeCash`).
- [ ] Messages d'état IAP distincts (achat, annulation, succès, échec).
- [ ] Bonus quotidien : récompense du jour, état réclamé/non réclamé,
      restauration.
- [ ] Événement : titre, description, récompense, état.
- [ ] Aucun libellé de diagnostic.

## Clés `.LANG`

| Famille | Nb | Exemples (section) | Confiance |
|---|---|---|---|
| `VIP_*` | 52 | `VIP_Title_*`, `VIP_BuyAcornsIncreaseLevel`, `VIP_MemberLevel` | élevée |
| `MessageIAP_*` | 46 | `MessageIAP_Popup_Buying/Cancelled/Complete/ConnectionFailed*`, `MessageIAP_Main_Button_GoToCoin/GoToCash/FreeCash` | élevée |
| `MessageDaily*` | 29 | `MessageDailyBonusRestoreMessage1`, `MessageDailyChallenge_Play` | élevée |
| `MainComm*`, `MainLiveOps*` | 100+ | `MainCommunityEvent_*` | élevée sur l'existence |

## Tables et sons

- Tables : `21_022` (niveaux VIP), `21_023` (récompenses), `21_024`
  (avantages), `21_025` (VIP), `21_019` (devises), `21_014`/`21_016`/`21_017`
  (événements), sauvegarde `IceAgeDailyBonus`. Confiance élevée sur les
  chaînes, basse sur les champs numériques non décodés hors tables listées.
- Sons : `sfx_ui_gold_vip_cue`, `sfx_ui_daily_bonus` (`FUN_0048d62c`,
  `FUN_00679b48`), `sfx_ui_commevent_win` (`FUN_007dc548`),
  `sfx_ui_confirm`, `sfx_ui_denied`, `sfx_ui_buy`, `sfx_ui_open`.

## Transitions

- [ ] Ouverture/fermeture des panneaux : `sfx_ui_open`/`sfx_ui_close`,
      retour `sfx_ui_back`.
- [ ] Popup IAP : états successifs (attente, résultat) et sons associés à
      relever par capture vidéo.
- [ ] Bonus quotidien : apparition et réclamation.

## Actions de test

| Action | Effet attendu |
|---|---|
| Ouvrir VIP | niveau, paliers, avantages, `sfx_ui_gold_vip_cue` si prévu |
| Achat IAP simulé/réel | message d'état conforme, monnaie créditée ou refus |
| Annulation IAP | message `Cancelled*`, aucun débit |
| Réclamer le bonus quotidien | récompense, `sfx_ui_daily_bonus`, état persisté |
| Événement gagné | `sfx_ui_commevent_win`, récompense affichée |
| Refus (solde/prérequis) | `sfx_ui_denied` |

## Scénario H2

```json
{
  "scenarios": [
    {"name": "vip", "original": "orig/09-vip.png", "reborn": "client/09-vip.png"},
    {"name": "daily_bonus", "original": "orig/09-bonus-quotidien.png", "reborn": "client/09-bonus-quotidien.png"}
  ]
}
```

## Critères de réussite

- [ ] Paires original/Reborn de même résolution ; seuil strict passe (ou
      relâchement justifié).
- [ ] Paliers/avantages affichés identiques aux tables pour le même profil.
- [ ] Messages d'état IAP et de bonus quotidien localisés.
- [ ] Sons VIP, bonus quotidien et événement vérifiés au journal.

## Limites et points à confirmer

- Écrans absents du client actuel (aucune touche ni panneau dédié).
- Aucune capture de référence ; positions natives inconnues.
- `sfx_ui_gold_vip_cue` : chaîne présente, xréf non collectée
  (recherche/30 §7).
- Certains champs numériques VIP/événements non décodés : ne pas figer
  d'attendu chiffré sans table ou test en jeu.
