# 70 — Contrôle à l'écran du panneau P=12 (C30)

Contrôle visuel du 27 décembre 2026 dans le worktree `agent/p12-controle`
(base `main` après C24). Aucune session Ghidra. Captures hors dépôt dans
`/home/yatomi/tmp/c30/`. Aucun contenu propriétaire dans le dépôt : uniquement
des noms de clés.

## Captures

- `capture938-panel3.png` — 938×522, panneau P=12 ouvert.
- `capture1280-panel2.png` — 1280×720, même panneau.

## Observations

- Le panneau de repli affiche 8 boutons orange visibles (fiches 6, 2, 3, 4,
  10, 11, 12, 13) plus la croix de retour (fiche 0). Les fiches masquées
  (1, 5, 7, 8, 9, 14, 15, 16, 17, 19) ne sont pas dessinées.
- Les libellés visibles correspondent aux clés `.LANG` présentes :
  `MainSettings`, `MainCustomerSupport`, `MainHelp`, `MainAbout`,
  `MainPrivacyPolicy`, `MainTermsOfUse`. Les fiches 6 et 13 restent sans texte
  (clés absentes du cache local).
- La croix de retour rouge est en haut à droite.
- Aucun débordement ni chevauchement visible à 938×522 et 1280×720.

## Écarts par rapport au dossier C23

Aucun écart fonctionnel constaté. Les rectangles absolus de `UI+1190[12]`
restent non décodés (C23 §12.1) ; la disposition de repli client est conservée.

## Tests

- `cargo test -p reborn-app --locked` : 112 réussis, 0 échec.
- `./dev agent check` : vert.
- Ajout du test `localized_labels_never_expose_raw_keys_or_markers`.
