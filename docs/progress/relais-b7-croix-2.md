# Relais · lot `b7-croix-2` — la croix de fermeture, « aucun changement »

Écart traité : **B7**. Note : [240-b7-croix-2.md](../../research/240-b7-croix-2.md).

## Ce qui a été fait

- Cause du « aucun changement » trouvée : `Market::draw` peignait la fiche 5
  **deux fois**, dans `STATIC_ROWS` (avant le fond 83) **et** à la fin de
  `draw` (par-dessus tout). Le dernier dessin gagnait, donc la croix restait le
  carré rouge 54×54 de la frame 12 de `28_000`.
- Le dessin final est supprimé : la croix n'est plus peinte qu'à sa place dans
  `STATIC_ROWS`, **avant** la fiche 83, comme le décrit le propriétaire
  (« la croix est sous l'interface de boutique qui fait voir une croix
  arrondie », `research/157` §7).
- Frame appuyée 32 pendant l'appui : conservée. Zone cliquable : `disc_hit` sur
  les bounds de la frame 12, `Release::Close` : inchangée.
- Test : `la_croix_reste_hors_du_panneau_et_au_dessus` vérifie maintenant que la
  fiche 5 précède la fiche 83 dans `STATIC_ROWS`.

## Limites / suite

- Vérification visuelle de ma part non concluante (la capture est tombée sur le
  dialogue du tutoriel, puis la fenêtre a été déplacée hors écran / fermée) :
  la comparaison avec la capture de l'original du 30 décembre reste l'essai du
  propriétaire.
- Toujours ouvert : le changement d'étape après `Release::Close`
  (`Stage::Market` → village) vit dans `hud.rs`, interdit à ce lot.
- Toujours ouvert : le masque rond (fiche 82 / drapeau `0x40`) n'est pas tranché.

## Entrées `UNKNOWNS` à ajouter (fichier interdit à ce lot)

1. **Fiche 82 de `19_019`** (id 214, `x 918`, `y 54`, `28_002` frame 102,
   bounds 63×65, `FillRect` blanc 431×150, drapeau `0x40`) : est-ce le disque
   blanc du bouton rond, ou un décor ? Le client ne traite pas le drapeau
   `0x40`.
2. **`00552bd4`** : zone cliquable réelle de la croix, absente du dump ; la
   règle du disque inscrit dans les bounds de la frame adoptée sans preuve.
3. **Fermeture de P19** : fonction qui ramène `Stage::Market` au village après
   le clic sur la croix, non décodée (`hud.rs`).
