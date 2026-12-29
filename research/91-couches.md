# 91 — Ordre des berges et de l'eau

Suite de [90](90-ocean.md). Dans libiceage.so ARM64, 004bc134 appelle
0049814c. 00498898 passe par 00497fc8 puis 004980d8 appelle 0052fd10
sur la liste 0 en mode virtuel. Voir [26](26-village-rules.md) pour
la clé signée de 0073dd6c et l'insertion avant les égaux. Le slot +a8
de la table 01934070 pointe aussi sur 0073dd6c (relocation 01934118).
0073d140–0073d15c fixe les demi-dimensions pour le tri.
En dessin direct, 0052adb0 puis 0052bde0 appellent 00551f60, liste 0,
mode 0. La deuxième boucle appelle +60 et suit +100 dans cet ordre.

Pour les modèles présents dans start.data, UI+a10 = 1, 0073b304
initialise +284 à 3 (0073b36c). 00721160 donne 1 aux chemins.
00713e80 donne 1 aux sous-types 2 et 3 ou si +144 vaut 2, puis le
sous-type 5 fait l'objet d'une distinction en 00713ee8–00713f4c.
Les trois noms comparés aux adresses 01665e66, 01665e6f, 01665e7d
gardent la priorité 1, les autres obtiennent 2 pour cette carte.
Ainsi la nappe animée de 58_006 passe avant les berges de 58_000,
elles-mêmes avant les arbres. L'ordre des lignes du fichier dessinait
le rectangle par-dessus les berges. Aucun nom n'est exclu du dessin.
