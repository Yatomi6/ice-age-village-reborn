# 53 — Consolidation du plan de corrections 1:1 (V12)

Note V12 du 26 décembre 2026, branche `agent/plan-corrections`, worktree
`agent/plan-corrections`. Elle consolide et déduplique les écarts restants des
passes V9, V10 et V11 en un plan unique priorisé et actionnable. Livrable
principal : [docs/validation/plan-corrections-1to1.md](../docs/archive/validation/plan-corrections-1to1.md).
Aucun code n'est modifié ; aucune capture, sauvegarde, table, `.LANG`, son ni
secret n'entre dans le dépôt.

## 1. Sources consolidées

| Source | Rôle | Passes couvertes |
|---|---|---|
| [45-validation-ecrans.md](45-validation-ecrans.md) | Note V5 (première passe, H2, causes) | V5 |
| [50-validation-post-r7.md](50-validation-post-r7.md) | Note V9 (textures originales, H2 avant/après) | V9 |
| [52-validation-post-r9.md](52-validation-post-r9.md) | Note V11 (scènes R9, clic réel, focus, transitions, sons) | V11 |
| [rapport-v9.md](../docs/archive/validation/rapport-v9.md) | Rapport priorisé après R7 | V9 |
| [rapport-v10.md](../docs/archive/validation/rapport-v10.md) | Rapport priorisé après R8 | V10 |
| [rapport-v11.md](../docs/archive/validation/rapport-v11.md) | Rapport priorisé après R9 | V11 |
| [checklists 01–11](../docs/archive/validation/README.md) | Référentiel des écrans et clés `.LANG` | V4/V8/V9/V10/V11 |

Note : la note V10 ([research/51-validation-post-r8.md](51-validation-post-r8.md))
n'était pas demandée dans la liste de lecture ; ses faits sont repris via le
rapport V10 et la synthèse du README de validation.

## 2. Méthode de consolidation

1. **Extraction** de tous les items restants de chaque rapport (P0/P1/P2).
2. **Déduplication** par cause racine et par écran : un item unique par écart
   réel, avec les références des passes qui l'ont observé.
3. **Reclassement** uniquement en cas de contradiction entre passes :
   - `Dino World`/`loterie`/barèmes : classés P2 (V10 §P2.13, aucun écran et
     barèmes non décodés) bien que cités dans le bloc P0 §5 de V11 ; les
     items « parties mini-jeux non exécutées » et « Dino/loterie » sont
     séparés (`PC-05` et `PC-20`).
   - « Écrans absents/incomplets » V9 : les écrans livrés par R6/R9 sont
     marqués résolus ; seuls les points encore ouverts sont conservés.
   - « Prix 0 » : résolu R8, conservé seulement l'historique en §7 du plan.
4. **Vérification de couverture** : chaque item des rapports V9/V10/V11 est
   rattaché à un `PC-NN` ou marqué résolu (matrice de traçabilité §3).
5. **Sourçage** : chaque item cite au moins un rapport/note + une preuve locale
   ou un test unitaire existant.

## 3. Matrice de traçabilité (items sources → PC-NN)

| Source | Item source | Destination |
|---|---|---|
| V9 | P0 §1 glyphes magenta | Résolu (R7) |
| V9 | P0 §2 `M` mini-jeux | Résolu (R8) ; reste vérification `PC-05` |
| V9 | P0 §3 prix `0` | Résolu (R8) ; repli nom `PC-18` |
| V9 | P0 §4 écrans menu/pause/options/langue/aide/crédits/contact | `PC-02` |
| V9 | P0 §4 VIP/IAP/bonus/événements | `PC-03` |
| V9 | P0 §4 statut/nom village/social | `PC-04` |
| V9 | P0 §5 écrans absents (nurserie, quêtes, onglets, succès, Dino, loterie) | R6/R9 livrés pour la plupart ; `PC-15`, `PC-20` |
| V9 | P0 §6 rendu 1:1 incomplet | `PC-01`, `PC-21` |
| V9 | P1 §7 mise en page/débordements | Recouvrements corrigés R8 ; layout restant `PC-01`, `PC-14` |
| V9 | P1 §8 libellés techniques | `[P]`/`[O]`/`[K]` retirés R8 ; restants `PC-07`, `PC-09`, `PC-19` |
| V9 | P1 §9 popup succès absent | `PC-15` |
| V9 | P1 §10 sons/transitions non vérifiés | `PC-12`, `PC-22` |
| V9 | P2 §11 accents | `PC-17` |
| V9 | P2 §12 repli prix `0` | Résolu (R8) |
| V9 | P2 §13 Dino World/loterie/barèmes | `PC-20` |
| V9 | P2 §14 logo titre | `PC-21` |
| V10 | P0 §1 menu/pause/options/langue/aide/crédits/contact | `PC-02` |
| V10 | P0 §2 VIP/IAP/bonus/événements | `PC-03` |
| V10 | P0 §3 statut/nom village/social | `PC-04` |
| V10 | P0 §4 rendu 1:1 incomplet | `PC-01`, `PC-21` |
| V10 | P0 §5 Dino World/loterie | `PC-20` |
| V10 | P1 §6 mini-jeux non exécutés | `PC-05` |
| V10 | P1 §7 popup succès absent | `PC-15` |
| V10 | P1 §8 actions de panneaux partielles | `PC-16` |
| V10 | P1 §9 `Quest_SkipBTN` brut | `PC-08` |
| V10 | P1 §10 boutons texte, marqueurs, accord, défilement | `PC-09`, `PC-14`, `PC-19` |
| V10 | P2 §11 accents | `PC-17` |
| V10 | P2 §12 repli nom brut | `PC-18` |
| V10 | P2 §13 sons/transitions | `PC-12`, `PC-22` |
| V10 | P2 §14 logo titre | `PC-21` |
| V11 | P0 §1 rendu 1:1 et mise en page | `PC-01` |
| V11 | P0 §2 menu/pause etc. toujours absents | `PC-02` |
| V11 | P0 §3 VIP/IAP/bonus/événements partiels | `PC-03` |
| V11 | P0 §4 statut/nom/social absents | `PC-04` |
| V11 | P0 §5 mini-jeux non exécutés + Dino/loterie | `PC-05`, `PC-20` |
| V11 | P1 §6 clic sol vide = achat implicite | `PC-06` |
| V11 | P1 §7 identifiants bruts / libellés / boutons durs | `PC-07`, `PC-08`, `PC-09` |
| V11 | P1 §8 sons d'achat absents du cache | `PC-10` |
| V11 | P1 §9 confirmation d'achat non implémentée | `PC-11` |
| V11 | P1 §10 transitions incohérentes | `PC-12` |
| V11 | P1 §11 navigation/retour et focus | `PC-13` |
| V11 | P1 §12 boutons/ergonomie | `PC-14` |
| V11 | P2 §13 accents | `PC-17` |
| V11 | P2 §14 séparateur de milliers | `PC-19` |
| V11 | P2 §15 marqueurs/icônes et repli nom brut | `PC-19`, `PC-18` |
| V11 | P2 §16 contenus aide/statut/événements client | `PC-02`, `PC-03`, `PC-04` |

## 4. Bilan chiffré

- **22 items uniques** : **5 P0**, **11 P1**, **6 P2**.
- **6 points résolus** vérifiés (glyphes, `M`, prix `0`, recouvrements,
  libellés techniques, écrans R6) à ne pas rouvrir sans régression.
- Correctifs rapides identifiés (effort S ou S–M) : `PC-06`, `PC-08`,
  `PC-10`, `PC-11`, `PC-18`.
- Blocages lourds (effort L) : `PC-01` (rendu 1:1), `PC-02`, `PC-03`,
  `PC-04` (écrans originaux), `PC-20` (Dino/loterie après décodage).

## 5. Décisions et limites

- Aucune nouvelle mesure : consolidation documentaire des preuves locales
  V9/V10/V11 (`~/iav-validation/...`) et des rapports versionnés.
- Les preuves locales restent hors dépôt ; la note ne copie aucun asset,
  texte `.LANG`, sauvegarde ni son.
- Les efforts et priorités sont indicatifs ; les valeurs non décodées
  (barèmes, champs numériques VIP/événements, sémantique `21_002.category`,
  durées de transition) restent marquées à confirmer et ne doivent pas être
  inventées.
- Aucun fichier interdit (`AGENTS.md`, `PROGRESS.md`, Cargo racine,
  `.github/`, `tools/check.sh`, `crates/**`, assets, sauvegardes, secrets) n'a
  été touché.
- Prochaine vérification : `./dev agent check` (format/tests) puis relecture
  par l'intégrateur ; les correctifs eux-mêmes seront traités par des tâches
  dédiées selon l'ordre recommandé du plan.
