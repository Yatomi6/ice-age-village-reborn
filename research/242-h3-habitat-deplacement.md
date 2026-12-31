# 242 — H3 : déplacer l'habitat pendant la pose guidée

Écart **H3** du relevé du 30 décembre. Sources : dump des 20 233 fonctions
(`~/tmp/reborn-exports/all.txt`), adresses Ghidra base `0x100000`.

## Ce qui est établi

1. **Le geste est un panoramique de caméra, pas un glisser de l'habitat.**
   `0052ef18` lit les entrées tactiles (`0072a9c0`) et ce pan est appelé par
   `006e4084` (« calcule un déplacement panoramique à partir des coordonnées
   tactiles et l'applique »). Le circuit de pose part donc du centre de
   l'écran : `004d5a1c` → `004d68c0` prend `local = (largeur/2, hauteur/2)`,
   `00497504` rend `(int)camera_x`, `(int)camera_y` (terme en pixels nul), puis
   `0065bf68`/`0065bf9c` donnent la case. Sans doute par paquets : `004d5a1c`
   n'a qu'un appelant, `004d1da8`.
2. **Aucune restriction de case n'est écrite dans le binaire.** Ni `004d68c0`
   ni `00498d84`, `004da8c4` ou `0065d4f0` ne comparent la case à une case
   imposée : il n'y a que les bornes de grille et l'occupation (masque).
   La restriction vient de **notre** client : `village.rs:1075` calcule
   `first_habitat_anchor(GRID.cell(CENTER))` **une seule fois au chargement** et
   ne le rejoue jamais quand la caméra bouge (`update_camera` n'appelle aucun
   ancrage de pose). La proposition reste donc figée sur `(8, 3)`.
3. **La confirmation** `00498d84` (`sfx_ui_confirm`, `UI+a45 = 1`) suit la même
   chaîne que l'aperçu : la case validée est la case courante du centre, pas une
   case mémorisée. La case du centre à la création resterait l'emplacement de
   départ.
4. **Le cas du tutoriel** (la quête attend la pose) n'est **pas** traité par
   cette lecture : je n'ai pas relu la condition de validation de la quête, ni
   prouvé que `004d1da8` est appelé à chaque image.

## Point ouvert (à reprendre)

- Prouver la périodicité : `004d1da8` → `004d5a1c` par image (probable : c'est
  la mise à jour du panneau) ou sur événement (alors le binaire restreindrait
  lui aussi la proposition). **C'est la question qui reste ouverte.**
- Côté client, le correctif à faire est : re-dériver l'ancre à chaque image
  depuis `GRID.cell(centre_écran)` quand la caméra bouge, avec le même rejeu
  `first_habitat_anchor`, et accepter la pose sur la case obtenue. Test
  déterministe : pose possible sur une case autre que `(8, 3)`.
- Ne pas toucher aux acteurs (Sid / Manny) ni à la croix H2, ni à la case
  initiale comme emplacement de départ.
