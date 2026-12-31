# 238 · Bonus en pourcentage des décorations (lot `decorations-bonus`)

Sources : `~/tmp/reborn-exports/all.txt` (hors dépôt), `research/98-compagnon-p6.md` P2,
`research/33`, `research/24 §3.4`.

- **La mécanique existe dans le binaire.** `FUN_00499c54 @ 0x499c54` (ligne 232148 du dump)
  recalcule le bonus cumulé de chaque objet placé (`objet+0x27c`) : il part du bonus courant
  (`local_c4 = (float)*(int *)(param_3 + 0x27c)`), parcourt la liste des objets posés
  (`UI+0x250..+0x260`), teste le chevauchement (`FUN_008696fc`) avec le rectangle d'aura de la
  décoration (`FUN_008696e4`, marge 3 tuiles, `+0x13a/+0x13c`), ajoute la contribution via
  `FUN_0049a1fc` (`*p = *p + (*p * DecoBonus_Increase) / 100.0`, design value lue par
  `FUN_007fe054`, chaîne `DecoBonus_Increase` à la ligne 232395), puis arrondit avec
  `boost::math::iround` (demi hors de zéro) et écrit `*(int *)(param_3 + 0x27c) = (int)fVar16`.
- **Qui reçoit le bonus** : `type == 0` (animal), `type == 1` (attraction), `type == 3` avec
  `subtype ∈ {0, 7, 9}` ; le pourcentage d'une décoration est `21_001` `ints[7]` (`+0x104`).
  Réimplémenté : `crates/reborn-formats/src/shop.rs::{receives_deco_bonus, DecorationAura,
  compute_deco_bonus_pct}` (confiance haute, `correspondance.json` : 0x499c54 et 0x49a1fc
  « réimplémenté »).
- **Effet sur le rendement** : `FUN_00572dbc` (P6 fiche 16, `research/98-compagnon-p6.md` P2) :
  `rendement = base + (base * bonus_pct) / 100`, `base = ints[4]` du modèle ; réimplémenté dans
  `crates/reborn-core/src/breeding.rs::habitat_yield`. Côté simulation, `deco_bonus_pct(index)`
  (`crates/reborn-core/src/simulation.rs:630`) construit les auras et applique la formule
  (`simulation.rs:688`) : la chaîne sourcée est donc complète dans `reborn-core`.
- **Écart constaté puis corrigé** : la fiche 16 appelait `habitat_yield(model.ints[4], 0)` (bonus
  forcé à 0). Correctif : `village.rs::preview_deco_bonus` calcule le bonus de l'habitat d'aperçu
  depuis `amz/start.data` et `21_001` (`shop::compute_deco_bonus_pct`, `vip.deco = 0` faute de
  progression VIP dans le profil), stocké dans `Projection::deco_bonus` ; `companion.rs`
  (`Panel::yield_text_with`) recalcule la fiche 16 au dessin avec
  `habitat_yield(base, bonus)`. Mesuré à l'exécution sur `/var/tmp/reborn-p55.qVWSpREh` :
  `Décorations : bonus cumulé de l'habitat 9 %.` → rendement `50` → `54` (`+54`).
- **UNKNOWNS à ajouter** (non résolu dans ce lot) :
  1. la clé `.LANG` / le gabarit qui affiche « +X % » du bonus de décoration n'est pas localisé
     (le dump ne contient que `DecoBonus_Increase`, design value, ligne 232395 ; les `.LANG`
     du cache sont des blobs binaires) ;
  2. le plafond/clamp de `FUN_00499c54` (`*piVar3` sur `UI+0x11e78`, comparaison
     `iVar14 <= (int)fVar15`) n'est pas reproduit par `compute_deco_bonus_pct`.

## Affichage du « +X % » (fiche de la décoration au marché)

- `FUN_005f28ec @ 0x5f28ec` (`appelée : 0x005e0850`, cas 0x13 = P19) remplit la description
  d'une décoration. Branche `sVar4 == 2` (type décoration) :
  - clé `.LANG` `MarketDecoration_Desc_Line2` (ligne 317930 du dump) ;
  - argument : `FUN_00730200(..., (float)*(int *)(lVar7 + 0x104) / 10.0, lang, "%1.1f")`
    (ligne 317944) — soit `ints[7]` **divisé par 10**, formaté à une décimale ;
  - textes : EN `BONUS +%s%%` (`lang/22.pak_000.bin`) ; FR `BONUS + %s %%`
    (`lang/22.pak_001.bin`).
- Aucune autre chaîne du dump ne porte un pourcentage de décoration (`%i%%`/`%d%%` : seule
  occurrence `-%d%%` ligne 333535, hors sujet) : la fiche du marché est le **seul** affichage.
- Le panneau P19 côté client est `crates/reborn-app/src/loading/market.rs`, hors périmètre de ce
  lot : l'affichage du pourcentage y reste à faire.
- **Unités** : `21_001` porte des entiers de 2 à 50 (`deco_sphinx` 50, `deco_firekingsid` 40,
  `deco_scratinice` 15, `deco_lavapit` 20, `deco_ufoinice` 30, `deco_entrance` 0). La fiche divise
  par 10 (« 5.0 » pour 50) alors que le bonus appliqué (`FUN_00499c54` → `objet+0x27c`, puis
  `FUN_00572dbc`) utilise la valeur entière. Écart non résolu → UNKNOWNS.

## Unité du bonus : valeur entière appliquée (écart d'affichage confirmé)

- Construction des auras dans `FUN_00499c54` (dump l. 232195-232199) :
  `if (type == 2 && *(int *)(lVar8 + 0x104) != 0)` puis
  `FUN_008696e4(&local_c0, x - 3, y - 3, largeur + 6, hauteur + 6, *(int *)(lVar8 + 0x104), lVar11)`.
  `FUN_008696e4 @ 0x8696e4` (20 octets) écrit ses six champs dans un enregistrement de `0x20`
  octets : `+0x0` objet, `+0x8/+0xc` position, `+0x10/+0x14` taille, `+0x18` **bonus**.
- La somme relit ce `+0x18` : `local_c8 = (float)*(int *)(*plVar2 + lVar10 + 0x18)` (l. 232231)
  puis `FUN_0049a1fc` majore du VIP `DecoBonus_Increase`. Le bonus appliqué est donc `ints[7]`
  **entier** (2..50), sans division.
- Conséquence : la fiche du marché (`MarketDecoration_Desc_Line2`, `ints[7] / 10.0` en `%1.1f`)
  affiche une valeur 10× plus petite que le bonus réellement appliqué (`deco_sphinx` : fiche
  « 5.0 % », bonus 50 %). C'est un comportement du binaire d'origine, pas une erreur du client.
- Filtres d'aura : l'objet est ignoré s'il est l'objet sélectionné (`UI+0x468`) ou si
  `FUN_0073dae4` est vrai — cette fonction ne teste que des types 3 (sous-types 3, 5, …), donc
  sans effet sur les décorations (`type == 2`) : `compute_deco_bonus_pct` reste équivalent.
