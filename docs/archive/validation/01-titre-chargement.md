# Checklist — écran titre et chargement

Source : [research/30-interface-1to1.md](../../../research/30-interface-1to1.md)
§3.1, §4, §7 ; capture V3 `client/01-titre.png` (local).

## Écrans attendus

- [ ] **Titre / chargement initial** : titre du jeu localisé, invite
      « Continuer » (`MainContinue`), fond et logo d'origine.
- [ ] **Chargement** (`MainMiscLoading`, `MainDownload`, `MainRetry`).
- [ ] **Continuer** (`MainContinue`) : entrée dans le village avec la
      sauvegarde existante ou un profil neuf.

## Éléments d'interface

- [ ] Titre `SNS_Game_Title` centré, échelle proportionnelle à la largeur.
- [ ] Invite `MainContinue` lisible sous le titre.
- [ ] Fond d'origine (art/atlas), pas des bandes dégradées de remplacement
      (écart P0 V3).
- [ ] Aucun libellé de diagnostic superposé.
- [ ] Curseur/état de chargement si `MainMiscLoading` est affiché.

## Clés `.LANG` (famille, preuve recherche/30 §4)

| Rôle | Clé | Section | Confiance |
|---|---|---|---|
| Titre | `SNS_Game_Title` | — | élevée (clé relue, §10) |
| Continuer | `MainContinue` | 44 | élevée |
| Chargement | `MainMiscLoading` | 37 | élevée |
| Invite chargement | `MainMiscTapToCont` | 38 | élevée |
| Téléchargement / reprise | `MainDownload`, `MainRetry` | 46, 47 | élevée |

## Tables et sons

- Tables : aucune table de layout ; pas de mise en page dans `21_0xx`
  (recherche/30 §6, confiance élevée).
- Musique : `m_title` en boucle sur les panneaux `0x0c`/`0x12`
  (`FUN_004bcc38`, confiance élevée sur l'appel, moyenne sur le rôle).
- Sons UI : `sfx_ui_confirm` (validation), `sfx_ui_open`/`sfx_ui_close`/
  `sfx_ui_back` pour d'éventuels panneaux (contexte moyen).

## Transitions

- [ ] Sortie du titre vers le village : fondu (IDs `0x0c`/`0x12`, §3.1).
      Durée `UI_TRANSITION_SECS = 0.22 s` provisoire, non mesurée
      (confiance basse) : relever la durée réelle sur capture vidéo Android.
- [ ] Arrêt de `m_title` à la sortie du titre (comportement attendu).
- [ ] Ordre et sons de fermeture des panneaux conformes à `FUN_004bcc38`
      (`sfx_ui_back` pour `0x0c`/`0x12` si applicable, à confirmer).

## Actions de test

| Action | Effet attendu |
|---|---|
| Attendre au titre | `m_title` joue en boucle, aucun clignotement |
| `Return` ou `Espace` | fondu vers le village, `m_title` s'arrête |
| Relancer avec sauvegarde | « Continuer » reprend l'état sauvegardé |

## Scénario H2

```json
{
  "name": "titre", "original": "orig/01-titre.png",
  "reborn": "client/01-titre.png", "threshold": 0, "max_diff_ratio": 0.0
}
```

## Critères de réussite

- [ ] Capture originale et Reborn à la même résolution, même langue, même
      état ; `threshold = 0` passe (ou seuil relâché avec justification).
- [ ] Clés `.LANG` effectivement utilisées (pas de repli anglais ni de texte
      codé en dur visible en FR).
- [ ] `m_title` joué puis arrêté à la sortie.
- [ ] Journal local sans erreur de chargement de police/atlas.

## Limites et points à confirmer

- Aucune capture de référence de l'écran titre ; seule la capture client V3
  existe (bandes dégradées, écart P0).
- Durée de fondu et rôle exact des IDs `0x0c`/`0x12` non lus dans le binaire
  (bloc UI non décompilé, recherche/30 §2 et §9).

## Exécution V9 (26 décembre 2026, base `e07c9e3`, R7 intégrée)

Captures locales : `~/iav-validation/post-r7/captures/01-titre.png`,
`02-village.png`, `10-deblocages.png` ; journal
`~/iav-validation/post-r7/logs/client.err`.

- [x] Glyphes sains : 0 pixel magenta (contre 7 696 en V5) ; conversion
      `0x4444` par `textures::prepare`.
- [ ] Fond de titre : paysage `30_003` module 2 (approximation R7, confiance
      faible) ; logo toujours absent (texte localisé, convention locale
      facultative `textures/title-logo.png`).
- [ ] Écrans de chargement/téléchargement (`MainMiscLoading`,
      `MainMiscTapToCont`, `MainDownload`, `MainRetry`) toujours absents ;
      reprise « Continuer » non démontrée par capture.
- [ ] Transition : durée 0,22 s provisoire (confiance basse), non mesurée.
- Détail : [rapport-v9.md](rapport-v9.md), §Synthèse et §Écarts restants.
