# Village — visibilité des parcelles

30 décembre 2026 · Tranche 1 ouverte · [Analyse 119](../../research/119-village-zones.md)

Le parcours direct du sol utilise le tableau de terrain. Le chargeur crée
des objets de parcelle dans les deux états. Le lien entre +e4 et la frame
affichée reste inconnu. À reporter par l'intégrateur dans U003 de
[UNKNOWNS](../../UNKNOWNS.md). Aucun changement Rust ni test différentiel
de rendu dans ce lot.

- `cargo test --locked -p reborn-app ground_steps_match_half_scale_tile`
  réussit. Ce test existant contrôle le pas de projection.
- `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
  lancé après compilation et interrompu par timeout à 35 s. Aucune capture
  ni validation visuelle.
