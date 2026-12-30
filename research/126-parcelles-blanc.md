# 126 — Neige des parcelles ouvertes

Dans le dessin direct standard, 0052adb0 rejoint 0052b48c après le fond
[122](122-village-parcelles.md). Si UI+1204f vaut zéro, 0052ba68 parcourt
les objets et retient les modèles (99,0) dont +e4 vaut 1. Le profil neuf
fournit ces ouvertures par la liste des parcelles de start.data (004bba68,
004bbe14–004bbf1c). Le bit 0x400 est effacé sur 7 × 7 à cette occasion,
mais le dessin ne le lit pas. Un verrou à +e4 nul et une absence d'objet
laissent le même fond dans cette passe, indépendamment des icônes.

0052ba68 balaye 14 colonnes et 7 lignes à partir du premier pivot ouvert.
La frame 16 de 17_000 mesure 336 × 168. Les pas projetés (+168,+84)
et (−168,+84) correspondent à sept cases sur X et Y. 0073c23c projette
la position augmentée des dimensions (+288/+28c, virtuel +48 de
01935ae8 → 0073d0ec). Pour le profil initial on utilise l'empreinte
7 × 7 de 004bba68. La fiche du modèle land_lock est absente de la table
21_001 locale, donc le décalage exact reste à confirmer par le propriétaire.

00551b38 dessine à zoom × UI+11e50 avec les voisins X−, X+, Y−, Y+.
Les deux premières frames sont 39/40 et 41/42 selon X− et Y−,
puis 43/44 selon X−. Pour (X−, X+) = 00, 01, 10, 11 viennent
respectivement 46 puis 49, 45, 47 puis 49, 48. Ajouter 51 si Y+ manque
et 53 si X+ manque. Aucun appel direct à 00551dd8 établi.

Histogrammes RGBA du cache privé, sans capture, sur les rectangles
de modules de 17_000. Le pixel le plus fréquent du module 12 (fond 5)
est (218,236,248,255), celui des modules 9 et 10 (46 et 48) est
(245,247,254,255). Il s'agit de textures avec variations, sans couleur
unie ni réemploi du chemin env_road (46_002).
