# Checklist — menu/pause, options, aide, crédits et contact

Source : [research/30-interface-1to1.md](../../../research/30-interface-1to1.md)
§3, §4, §6, §7.

## Écrans attendus

- [ ] **Menu principal / pause** : reprendre, aide, options, langue,
      notifications, réinitialiser, quitter.
- [ ] **Options / réglages** : sons, notifications, langue, connexion.
- [ ] **Aide** (`MainHelp_*`), avec catégories.
- [ ] **Crédits** (`MainCredits_*`, table `21_021`).
- [ ] **Contact** (`Contact_*`, table `21_027`).

## Éléments d'interface

- [ ] Liste de menu avec libellés `.LANG` et sélection visible.
- [ ] Options : interrupteurs/valeurs (sons, notifications) reflétant l'état.
- [ ] Langue : choix des 16 langues disponibles, application immédiate
      attendue (à confirmer).
- [ ] Aide : catégories (`MainHelp_Category_GeneralInterface`, `WorldMap`,
      `InGamePurchase`, sections Gameplay) et lignes de `21_026`.
- [ ] Crédits : 330 chaînes de `21_021`.
- [ ] Contact : pays/contacts de `21_027`.
- [ ] Aucun libellé de diagnostic.

## Clés `.LANG`

Famille `Main*` (540 clés, §4 ; confiance élevée sur l'existence) :

| Rôle | Clé | Section |
|---|---|---|
| Reprendre | `MainResume` | 9 |
| Aide | `MainHelp` | 10 |
| Options | `MainOptions` | 11 |
| Langue | `MainLanguage` | 12 |
| À propos | `MainAbout` | 13 |
| Réglages | `MainSettings` | 16 |
| Sons | `MainSounds` | 17 |
| Notifications | `MainNotifications` | 18 |
| Connexion | `MainConnect` | 19 |
| IGM | `MainIGM` | 28 |
| Réinitialiser | `MainReset` | 29 |
| Quitter | `MainQuit` | 48 |

Aide : `MainHelp_*` (82 clés). Crédits : `MainCredits_Title`. Contact :
`Contact_Contact_Menu_Title/Address/Email`.

## Tables et sons

- Tables : `21_021` (crédits), `21_027` (contacts), `21_026` (576 lignes
  d'aide ; **pas** une table de layout, `FUN_007ba018`). Confiance élevée
  sur les chaînes, basse sur les champs numériques de `21_026`.
- Sons : `sfx_ui_open`, `sfx_ui_close`, `sfx_ui_back`, `sfx_ui_select`,
  `sfx_ui_confirm`, `sfx_ui_denied` ; `m_title` au retour titre (IDs
  `0x0c`/`0x12`, §3.1).

## Transitions

- [ ] Pile de retour `FUN_0049e844` : si un panneau bloquant (`6`, `7`,
      `0x2f`) est ouvert, `sfx_ui_denied` et pas de fermeture ; sinon
      `sfx_ui_back` puis fermeture ordonnée `6`, `0x6d`, `7`, `0x2f`, `0x67`,
      `0x55`, `0x56`.
- [ ] Fermeture de panneau : `sfx_ui_back` (IDs `6`, `7`, `0x2f`, `0x56`,
      `0x67`, `0x6d`, `0x4e`, défaut `0x55`) ; `sfx_ui_snap` pour `0x55` si
      `0x6d` ouvert (`FUN_004bcc38`).
- [ ] Retour au menu titre (IDs `0xc`/`0x12`) : `m_title` (durée 300 via
      `FUN_00741c44`).
- [ ] Comparer les durées d'animation sur capture vidéo.

## Actions de test

| Action | Effet attendu |
|---|---|
| Ouvrir le menu/pause | panneau, `sfx_ui_open` |
| Reprendre | panneau fermé, `sfx_ui_back`/`sfx_ui_close` |
| Changer un réglage | valeur conservée, son de confirmation |
| Changer de langue | libellés rechargés depuis `.LANG` |
| Ouvrir l'aide | catégories, lignes d'aide, retour `sfx_ui_back` |
| Ouvrir crédits/contact | contenu des tables `21_021`/`21_027` |
| Retour bloqué par popup | `sfx_ui_denied`, rien ne se ferme |
| Réinitialiser / quitter | confirmation puis action documentée |

## Scénario H2

```json
{
  "scenarios": [
    {"name": "pause", "original": "orig/08-pause.png", "reborn": "client/08-pause.png"},
    {"name": "options", "original": "orig/08-options.png", "reborn": "client/08-options.png"},
    {"name": "aide", "original": "orig/08-aide.png", "reborn": "client/08-aide.png"}
  ]
}
```

## Critères de réussite

- [ ] Paires original/Reborn de même résolution ; seuil strict passe (ou
      relâchement justifié).
- [ ] Clés `.LANG` utilisées (pas de repli anglais ni de texte en dur en FR).
- [ ] Pile de retour et sons conformes à `FUN_0049e844`/`FUN_004bcc38`.
- [ ] `m_title` joué au retour titre.

## Limites et points à confirmer

- Correspondance ID de panneau (`6`, `7`, `0x2f`, `0x55`, `0x56`, `0x67`,
  `0x6d`, `0x4e`) ↔ nom d'écran non établie (recherche/30 §9.2).
- Client actuel : menu titre seulement, pas de panneau pause complet ni
  options (recherche/36 §2).
- Aucune table de layout d'écran ; positions inconnues.

## Exécution V8 (26 décembre 2026, base `5710733`)

Captures locales : `~/iav-validation/restants/16-menu-pause-echap.png`,
`21-aide-touche-H.png` (1280×720).

- [ ] Menu/pause : `Échap` en village ne produit aucun changement (capture
      identique au village, 0 px divergent) ; aucun état ni panneau (P0).
- [ ] Aide : `H` sans effet (capture identique au village) ; aucune clé
      `MainHelp_*` ni table `21_026` utilisée dans `main.rs` (P0).
- [ ] Options, langue, crédits (`21_021`), contact (`21_027`), pile de retour,
      `m_title` : absents ou non testables (P0).
- Détail et corrections : [rapport-v8.md](rapport-v8.md), §08 et §4.2.