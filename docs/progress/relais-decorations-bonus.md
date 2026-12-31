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

## Affichage du « +X % » : source trouvée (reste à coder dans `market.rs`, hors périmètre)
- `FUN_005f28ec @ 0x5f28ec`, clé `MarketDecoration_Desc_Line2`, argument `ints[7] / 10.0` en
  `%1.1f` (ligne 317944) ; FR `BONUS + %s %%`, EN `BONUS +%s%%`. Détail dans
  `research/238-decorations-bonus.md`.

## Reste / inconnues
1. Codage de la fiche décorée dans `crates/reborn-app/src/loading/market.rs` (interdit à ce lot).
2. Clamp `UI+0x11e78` de `FUN_00499c54` : non reproduit (UNKNOWNS).
3. `vip.deco` du profil d'aperçu fixé à 0 (pas de progression VIP dans ce profil) : à relire
   contre une sauvegarde réelle.
4. RÉSOLU : l'unité du bonus est `ints[7]` entier (aura `+0x18` de `FUN_008696e4`, appel
   l. 232197) ; la division par 10 de `MarketDecoration_Desc_Line2` est un pur affichage.

## Clôture du lot
- Le marché d'aperçu ne liste que les animaux (`initial_animals`, `market.rs:67` et
  `model.type_ != 0` rejeté ligne 140) : aucune carte de décoration n'existe encore, donc la
  ligne `BONUS + %s %%` n'a pas de support d'affichage. Elle relève de la tranche « boutique »
  (catégories de décorations), pas de ce lot.
- Tests : `cargo test --locked -p reborn-core --lib breeding::tests` (12) et
  `cargo test --locked -p reborn-app` (183 passés, 4 ignorés) ; `./dev check` rc=0.
- Limite : vérification visuelle de la fiche à l'écran non obtenue (fenêtre Grim instable,
  dialogue d'intro à passer) ; le bonus est prouvé par le journal d'exécution
  (`Décorations : bonus cumulé de l'habitat 9 %.`) et par les tests.
