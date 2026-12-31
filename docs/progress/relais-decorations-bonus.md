# Relais · lot `decorations-bonus` (bonus en pourcentage des décorations)

État : **sources établies, correctif non encore posé** (budget d'appels épuisé, relais rendu).

## Établi (cité)
- `FUN_00499c54 @ 0x499c54` : somme des auras de décorations qui chevauchent l'objet placé
  (`FUN_008696e4` marge 3, `FUN_008696fc` chevauchement), chacune majorée de `DecoBonus_Increase`
  (`FUN_0049a1fc`), arrondie `iround`, écrite dans `objet+0x27c`. Voir `research/238-decorations-bonus.md`.
- `FUN_00572dbc` : `rendement = base + (base * bonus_pct) / 100` (`breeding.rs::habitat_yield`).
- `crates/reborn-core/src/simulation.rs:630/688` calcule déjà `deco_bonus_pct` et l'applique au rendement.

## Reste à faire
1. `crates/reborn-app/src/loading/companion.rs:590` : passer `0` → bonus réel de l'objet
   (auras des décorations placées du village, via `simulation::Run::deco_bonus_pct` ou
   `shop::compute_deco_bonus_pct`). Attention : `companion.rs` sert aussi la boutique (pas
   d'objet placé → bonus 0).
2. Test déterministe : rendement sans décoration (`50`) et avec deux auras +10 % (+25 % déjà
   couvert par `shop.rs` `compute_deco_bonus_pct`), et affichage du pourcentage.
3. Affichage du « +X % » : clé `.LANG` inconnue (voir UNKNOWNS ci-dessus).

## Vérifié
- `./dev check` lancé une fois après ce commit (voir sortie du lot).
- Aucun fichier de code modifié dans ce lot : risque de régression nul.
