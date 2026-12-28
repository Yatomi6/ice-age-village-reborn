# Checklist — VIP, achats IAP, bonus quotidien et événements

Source : [research/30-interface-1to1.md](../../../research/30-interface-1to1.md)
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

## Exécution V8 (26 décembre 2026, base `5710733`)

Captures locales : `~/iav-validation/restants/20-deblocages.png`,
`24-deblocages-938x522.png` (panneau L, hors checklist VIP) ; journal
`~/.local/state/reborn/agent/validation-restants/client.log`.

- [ ] Écrans VIP, IAP, bonus quotidien, événements : absents (aucune clé
      `VIP_*`, `MessageIAP_*`, `MessageDaily*`, `MainComm*` dans `main.rs`)
      (P0).
- [x] Tables chargées : `bonus VIP 21_023=51`, paliers `21_018=10` au journal.
- [ ] Bonus VIP de montée de niveau uniquement (calcul L2/L3, sans écran).
- [ ] Panneau `L` `DEBLOCAGES` : 10 paliers `21_018` affichés (dont Dino
      World 25/35), descriptions débordant sur la boutique ; ce n'est pas
      l'écran VIP.
- Détail et corrections : [rapport-v8.md](rapport-v8.md), §09 et §4.3.

## Exécution C6 (27 décembre 2026, branche `agent/vip-evenements`, base `e3c2199`)

Implémentation : `crates/reborn-app/src/ui_vip.rs` (nouveau) + câblage
additif `main.rs` + `reborn-core::vip` + `reborn-formats::daily_bonus`.
Détail et provenance : [research/54-vip-evenements.md](../../../research/54-vip-evenements.md),
[progress/vip-evenements.md](../progress/vip-evenements.md).

- [x] Écran VIP : onglet `VIP` (`V`), niveau/palier (`21_022`, `21_025`),
      jauge `VIP_Level_Progress`, avantages localisés (`21_023`/`21_024`),
      aperçu du palier suivant (`VIP_ReachVIPToUnlock`,
      `VIP_BuyAcornsIncreaseLevel`).
- [x] Écran IAP : sous-onglets pièces/glands (grille 6 packs,
      `MessageIAP_*_Pack_N`), modale 4 états distincts (`Buying`,
      `Cancelled`, `Complete`, `ConnectionFailed`) ; aucun paiement réel ni
      crédit de monnaie.
- [x] Bonus quotidien : onglet Quotidien, jour `DailyBonus_Day1..5`, état
      réclamé (coche, sans bouton) / non réclamé (`MainCollectButton`),
      message de restauration, persistance atomique dans le sidecar local
      `IceAgeDailyBonus.reborn.json` ; original `IceAgeDailyBonus` lu en
      lecture seule (codec 64 octets).
- [x] Événements : onglet Événements (`E`), thèmes `21_014` localisés
      (titre + description), projets `21_016` nommés via `21_001` ; thème
      inconnu masqué.
- [x] Plus d'identifiants bruts `V`/`E` : ces panneaux ne passent plus par
      `scene_ui` ; `Info` boutique utilise déjà `MainItem_World`.
- [x] Survol/appui/focus, hitbox ≥ 44 px (`MIN_HITBOX`), molette sur les
      listes VIP/Événements.
- [ ] Vérification visuelle / paires original-Reborn : non faite (aucun
      lancement graphique C6, pas de capture).
- [ ] Champs à confirmer : compteur VIP exact (solde vs acheté), règles de
      série du bonus quotidien, quantités/prix des packs IAP, champs du
      fichier `IceAgeDailyBonus` (u32 observés 500/590/690/790),
      `21_016.price`, récompenses/états des événements.
- [ ] Sons dédiés (`sfx_ui_gold_vip_cue`, `sfx_ui_daily_bonus`,
      `sfx_ui_commevent_win`) non déclenchés ; seuls les sons génériques de
      sélection/retour du clic sont joués.
- Tests : `cargo test -p reborn-formats --locked`, `-p reborn-core --locked`,
      `-p reborn-app --locked` et `./dev agent check` (voir
      `docs/progress/vip-evenements.md`).