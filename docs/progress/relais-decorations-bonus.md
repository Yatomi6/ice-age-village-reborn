# Relais · lot `decorations-bonus` (bonus en pourcentage des décorations)

État : **corrigé et vérifié à l'exécution** (reste l'affichage du « +X % », non sourcé).

## Fait
- `crates/reborn-app/src/loading/village.rs` : `preview_deco_bonus` (`FUN_00499c54`,
  `shop::compute_deco_bonus_pct`, marge 3 tuiles) appliqué à l'habitat placé `(4, 7)` de
  l'aperçu, exposé par `Projection::deco_bonus_pct`.
- `crates/reborn-app/src/loading/companion.rs` : `Panel::yield_text_with` recalcule la fiche 16
  avec `breeding::habitat_yield(base, bonus)` (`FUN_00572dbc`) ; séparateurs `.LANG` mémorisés
  au chargement (`amount_with`), `amount` inchangé pour le reste.
- `crates/reborn-core/src/breeding.rs` : test `deco_aura_raises_habitat_yield` (aura +10 %
  chevauchante, aura hors portée ignorée, `50` → `55`).

## Mesuré
- Exécution réelle sur `/var/tmp/reborn-p55.qVWSpREh` (market) :
  `Décorations : bonus cumulé de l'habitat 9 %.` → fiche 16 : `+54` (50 + 50×9/100).
- `cargo test --locked -p reborn-core --lib breeding::tests` : 12 passés.
- `cargo test --locked -p reborn-app` : 183 passés, 4 ignorés.

## Reste / inconnues
1. Clé `.LANG` du « +X % » de la décoration : inconnue (UNKNOWNS).
2. Clamp `UI+0x11e78` de `FUN_00499c54` : non reproduit (UNKNOWNS).
3. `vip.deco` du profil d'aperçu fixé à 0 (pas de progression VIP dans ce profil) : à relire
   contre une sauvegarde réelle.
