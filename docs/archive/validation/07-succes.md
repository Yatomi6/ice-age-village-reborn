# Checklist — succès

Source : [research/30-interface-1to1.md](../../../research/30-interface-1to1.md)
§4, §7 ; capture V3 `client/05-succes.png` (locale).

## Écrans attendus

- [ ] **Panneau SUCCÈS** : liste des 37 succès avec état débloqué/verrouillé.
- [ ] **Popup de succès** (`Achievement_Popup_Complete`).

## Éléments d'interface

- [ ] Titre et description de chaque succès depuis les clés
      `Achievement_Title_*` et clés description associées.
- [ ] Icône/état verrouillé ou débloqué, progression si applicable.
- [ ] Popup de complétion avec titre, récompense et bouton de validation.
- [ ] Panneau lisible sans recouvrir la barre basse ; bordures non
      débordantes (écart P1 V3).
- [ ] Aucun libellé de diagnostic (`[K]`).
- [ ] Accents/glyphes : vérifier le rendu des titres (limite `1_000` connue,
      écart P2 V3 « SUCCES » sans accent).

## Clés `.LANG`

- Famille `Achievement_*` (75 clés, §4) : `Achievement_Popup_Complete` (0),
  `Achievement_Title_Achievement1`… (1…). Confiance élevée sur l'existence,
  moyenne sur l'affichage par écran.
- Bandeau/outils HUD : `MessageHUD_Tools_*` selon l'accès.

## Tables et sons

- Tables : `21_005` (37 succès : nom, clé titre, clé description,
  référence, 6 u32), `21_007`/`21_008`, sauvegarde
  `IceAgeNewAchievements`. Confiance élevée sur `21_005`.
- Sons : `sfx_achievement` (`0x59a310`), `sfx_ui_star_collected`
  (`FUN_006d8e7c`, `FUN_007207f4`), `sfx_ui_open`/`sfx_ui_close`.

## Transitions

- [ ] Fondu + glissement 40 px (`Fade`, 0.22 s provisoire, confiance basse) ;
      relever la durée/amplitude sur capture vidéo.
- [ ] Popup de succès : entrée/sortie et son `sfx_achievement`.
- [ ] Fermeture : `sfx_ui_close`, retour `sfx_ui_back`.

## Actions de test

| Action | Effet attendu |
|---|---|
| Ouvrir les succès (`K`) | 37 entrées, `sfx_ui_open`, fondu |
| Débloquer un succès en jeu | popup `Achievement_Popup_Complete`, `sfx_achievement` |
| Fermer le popup | récompense visible, son de fermeture |
| Fermer le panneau (`K`/retour) | `sfx_ui_close`, fondu inverse |

## Scénario H2

```json
{
  "name": "succes",
  "original": "orig/05-succes.png",
  "reborn": "client/05-succes.png",
  "threshold": 0, "max_diff_ratio": 0.0
}
```

## Critères de réussite

- [ ] Paires original/Reborn de même résolution et même sauvegarde ;
      seuil strict passe (ou relâchement justifié).
- [ ] 37 succès listés, titres/descriptions issus de `.LANG`.
- [ ] Popup et son `sfx_achievement` vérifiés.
- [ ] Plus de débordement ni de recouvrement illisible (écart P1 V3).

## Limites et points à confirmer

- Aucune capture de référence ; positions natives inconnues.
- Glyphes accentués non mappés dans `1_000` (recherche/25, §11 de
  recherche/30) : documenter l'écart plutôt que le masquer.
- Durée de transition provisoire.

## Exécution V8 (26 décembre 2026, base `5710733`)

Captures locales : `~/iav-validation/restants/17-succes.png` (1280×720),
`23-succes-938x522.png` ; journal
`~/.local/state/reborn/agent/validation-restants/client.log`.

- [x] `K` ouvre le panneau : 37 entrées localisées (`0/37` au journal),
      `sfx_ui_open`/`sfx_ui_close` câblés (code, non écoutés).
- [ ] Popup de succès (`Achievement_Popup_Complete`) : absent de `main.rs` ;
      `sfx_achievement` joué sans affichage (P1).
- [ ] Mise en page : panneau 600×581 dès `y=64` (`main.rs` l. 3267-3275) ;
      recouvre OBJECTIFS et passe sous la barre basse à 938×522 (entrées
      coupées).
- [ ] « SUCCES » sans accent, suffixe `[K]`, texte magenta (P0/P1/P2).
- Détail et corrections : [rapport-v8.md](rapport-v8.md), §07 et P0/P1.