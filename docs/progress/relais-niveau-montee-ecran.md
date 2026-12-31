# Relais — `niveau-montee-ecran`

[Sources et chiffres](../../research/226-niveau-montee-ecran.md).

## Ce qui a régressé au lot -7

Rien sur la conversion : elle était juste. `unit` vaut `écran / canevas logique`
et `draw` reçoit bien `width` logique + `height = 640` (hud.rs:1364), donc
`measured_px(...) × unit` donnait exactement la mesure de `research/208`.
Le panneau sortait à `11,004 %..89,050 %` × `34,733 %..96,947 %` de la fenêtre :
c'est **la mesure qui était en retrait**, pas la conversion. Le propriétaire
voit l'original plein écran.

## Changement

`crates/reborn-app/src/loading/level_up.rs` :

- nouvelle constante `PANEL_FULL = [0, 0, 1, 1]` ;
- `measured_box(BACKGROUND)` la renvoie (panneau peint) et
  `paint_measured_backdrop` l'emploie pour l'intérieur bleu ;
- `MEASURED_PANEL` et `MEASURED_BLUE_FILL` restent déclarés et testés comme
  relevé de capture, mais ne pilotent plus le dessin ;
- titre, chiffres, 5 cartes et bouton `CONTINUE` inchangés (fractions mesurées) ;
- quatre tests de mesure mis à jour pour figer le plein écran à 1280 × 720,
  1920 × 1080 et 2560 × 1440.

Rien d'autre n'est touché : panneau `0xb` par-dessus P0, barre du HUD, réplique
de Sid, marche, caméra et achat du bébé sont hors de ce fichier.

## Étoiles bleues d'XP — non dessinées

`FUN_0073de04` est lu en entier : couleur `0x29ACFF`, **6 quads** (5 à ±`f`
autour de `(int[p+0x264], int[p+0x268])`, 1 au centre), `f = (DAT_019ac320 ×
f32[UI+0x11e50]) × 2`. La fiche porteuse est `FUN_00721d20` : écran courant
(`ctx+0x710`) et `FUN_004954a4(ctx, 7) & 1` requis ; le seuil `0x23` est une
proximité de 35 px (`char[p+0x2a3]`, type virtuel `2`), pas un compteur.
**La taille des quads est introuvable** dans ces deux fonctions (état ambiant
`p+0x110` posé par `FUN_0073f140` / `FUN_00856608`) : non dessinée, pas
d'invention.

## Limite

`level_up::draw` n'est appelé qu'après la sortie du tutoriel (voir `research/217`
§3) : l'aperçu `REBORN_HUD_PREVIEW=market` ne montre pas la montée de niveau
sans clic du joueur. Comparaison visuelle à l'original : à faire par le
propriétaire après clics.

`cargo test --locked -p reborn-app level_up` : **29 passés, 0 échec**.
