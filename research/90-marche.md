# 90 — Création des marcheurs et liste active

Analyse du binaire ARM64 fourni, adresses Ghidra (ELF + 0x100000).
Les membres de l’habitat de 0070c830 et 0070cbb8 ont leur propre
lecteur. Les marcheurs ont une autre table virtuelle.

## Identification

Les relocations de [26](26-village-rules.md) donnent la table Villager
01935180. 00721e40–00721e4c écrit précisément cette adresse dans
l’objet construit par 00721dec. Les slots +10, +18, +60, +a8 et +110
visent 00722068, 0071b354, 0071c050, 0071c298 et 0071b12c.

00643cdc alloue le gestionnaire 019af6b0. 006e7e38 appelle 00721dec
en 006e7ebc vingt fois, avec objets de taille 0x340. Ces vingt objets
ne correspondent pas à vingt animaux visibles. Le constructeur de base
0071b018 laisse +310 à zéro. 006e879c réutilise la liste +30 ou crée
un objet par 006e8868. Il appelle ensuite le slot +110, 0073cdfc,
0071b45c, active +310, insère dans la liste +18 puis appelle 00497fc8.
006e80f4 et 006e8328 traitent les sorties de cette liste.

## Déclenchement

0052e8b4–0052e8b8 appelle 006e81e4 qui attend UI+acd, écrit par
004a9630–004a963c depuis 00496ffc. Il met à jour les actifs, cumule
UI+cc0, teste strictement plus de 10000 et compare le nombre actif au
plafond 006e8494. Ce plafond est nul dans le monde alternatif.
Sinon, compter dans UI+1de8 les objets avec +2ab non nul et +e4 égal
à 1. Prendre le minimum signé (0072abf0) entre le compte moins deux
augmenté du réglage 199 et le réglage 761, via 004929b8 et 0067cd78.

006e8544 compte les objets acceptés par les tests de 0073dae4 et
0073b5fc. Une deuxième passe incrémente le rang avant la comparaison
avec le produit tronqué du compte par 0072ac1c. Si cet essai échoue,
006e81e4 cherche deco_entrance via 00499864 (entrée présente dans
start.data). Si la recherche échoue, retour avant remise à zéro du temps.

## Apparition et dessin

006e8624 exige g_preferSDFolder (relocation ELF 01883cd8).
004a5c18–004a5c2c le met à 1 si 007465a8 renvoie vrai. Cette fonction
appelle IsDataDownloadFinished, signature ()Z, en JNI. La présence
d’une texture dans le cache ne prouve pas l’état de cette garde.

0065d4f0 cherche depuis les coordonnées de l’objet avec les paramètres
0x6f0, 1, 1, 0x6f4, −1. Les coordonnées valides passent par 0065c030
et 0065c044. 006e872c transmet le groupe /46 (0165ce74), l’entrée 7,
la variante tronquée de deux fois 0072ac1c et la direction 1. 0071b45c
donne pour cette direction 3 + variante × 9. 0071b354 associe le lecteur
en boucle. 0071c050 projette, applique l’opacité +280 et l’échelle
zoom × UI+11e50 × 0,75. La mise à jour 00722068 vérifie +310 puis
fait progresser l’opacité et compare le temps au réglage 192.

Reste à établir l’état initial du téléchargement et des listes du village,
les masques de terrain effectivement occupés et les transitions de trajet
0071b84c, 0071b9b8 et 0071ba80. Aucun marcheur placé arbitrairement.
