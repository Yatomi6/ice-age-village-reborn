# 226 — panneau de montée de niveau (`0xb`) : couverture plein écran et étoiles bleues

1. **Couverture, chiffres obtenu / attendu.** Le lot -7 convertissait déjà la
   mesure par `unit` (`pos * unit`) : la boîte peinte était donc exactement la
   mesure de `research/208`, soit `11,004 % .. 89,050 %` en x et
   `34,733 % .. 96,947 %` en y (à 1280 × 720 : `x 140,8..1139,9`,
   `y 250,1..698,1`, vérifié par `level_up_panneau_mesure_couvre_les_memes_fractions_a_toute_resolution`).
   Attendu par le propriétaire (essai du 30 décembre) : **toute la fenêtre**
   (`0..1` × `0..1`). Écart = 11,0 % de marge à gauche, 11,0 % à droite,
   34,7 % en haut, 3,1 % en bas. Correction : constante `PANEL_FULL = [0,0,1,1]`
   employée par `measured_box(BACKGROUND)` **et** par l'intérieur bleu de
   `paint_measured_backdrop` ; `MEASURED_PANEL` / `MEASURED_BLUE_FILL` restent
   consignés comme relevé de capture mais ne pilotent plus le dessin. Le titre,
   les chiffres, les 5 cartes et le bouton `CONTINUE` gardent leurs fractions
   mesurées (bloc centré à 50,03 % / 49,89 %).
2. **Émetteur des étoiles bleues `FUN_0073de04` (relu en entier).** Couleur
   `0x29ACFF` (`0x3e23d70a / 0x3f2d9168 / 0x3f800000`, branche
   `ctx+0x11fe8 == 0`), sinon `0x3f50d0d1 / 0x3f62e2e3 / 0x3e828283`. **6 quads** :
   les 5 appels `FUN_008565dc` autour du centre `(int[p+0x264], int[p+0x268])`
   avec ± `f` puis le 6ᵉ au centre exact ; `f = (DAT_019ac320 × f32[UI+0x11e50]) × 2`.
   `FUN_00856608` pose la couleur, `FUN_0073f140(v, 4)` puis `(v, 1)` encadrent
   la passe, `FUN_00856964` (vide) est appelé après chaque quad.
3. **Fiche porteuse (seuil `0x23`).** `FUN_00721d20` : `param_1 != *(ctx+0x710)`
   (écran courant) → `return` ; sinon `FUN_004954a4(ctx, 7) & 1 == 0` → `return`.
   Sinon `FUN_0073de04`. Le seuil `0x23` (35 px) est un test de **proximité** :
   si `char[p+0x2a3] != 0` et que `|dx| < 0x23` et `|dy| < 0x23` et le type
   virtuel vaut `2`, on saute directement au dessin (`LAB_00721dd0`). Ce n'est
   donc pas un seuil de niveau ni de décompte de frames.
4. **Taille des quads : inconnue.** Elle n'est pas dans `FUN_0073de04` : elle
   vient d'un état ambiant posé par `FUN_0073f140` / `FUN_00856608` (contexte
   `p+0x110`). Les 6 quads ne sont donc **pas dessinés** : valeur par défaut
   interdite. Voir UNKNOWNS.
5. **Ancienne piste planche.** `level_up_has_no_blue_star_animation_in_its_table`
   reste vert : la table `19_011` ne porte ni anim 9–11 de `36_004` ni 7–19 de
   `24_001` pour ce panneau. Les 2 étincelles blanches de la capture restent
   peintes par `MEASURED_STARS`.

Tests : `cargo test --locked -p reborn-app level_up` → **29 passés, 0 échec**
(`level_up_peint_le_fond_mesure` et
`level_up_panneau_mesure_couvre_les_memes_fractions_a_toute_resolution`
figent désormais le plein écran ; `level_up_panneau_mesure_contredit_le_modele`
et `level_up_interieur_bleu_mesure_1424_605_sur_la_capture` gardent le relevé).
Non vérifié : rendu réel du panneau dans la fenêtre — `draw` n'est appelé
qu'après la sortie du tutoriel (voir `research/217` §3), donc l'aperçu
`REBORN_HUD_PREVIEW=market` ne le montre pas sans clic.
