# 115 — V2, recherche du vol ambiant

## Carte

Dans le cache de prévisualisation, le comptage des noms par préfixe
(`grep -Eio '[a-z]+_\w+' amz/start.data | cut -d_ -f1 | sort | uniq -c`)
donne 676 occurrences env, 76 ld, 6 deco et 1 fun. Les sept noms env
désignent route, rocher et arbres. Aucun spe ou fau. Ce comptage de mots
ne mesure pas le nombre de placements.

Dans `strings tables/21_001.bin`, parmi les chaînes commençant par
env_, spe_ ou fau_, le seul nom contenant bird est `env_footprintbird`,
voisin des empreintes d'ours et de cheval. Absent de la carte, il n'a
aucune citation littérale dans les 20 233 fonctions du dump. Cela laisse
ouverts les accès par indice et les animations intégrées à un autre décor.

## Deux pistes à distinguer

- `ani_littlebird` mène à 008c4fa0 (all.txt, ligne 763030). Ses trois
  appelants directs 008aec8c, 008c3e10 et 008c438c mentionnent tous
  FlyingAnimals. En 008c3e10, le premier argument transmis ligne 762420
  est le nœud Event auquel la fonction vient d'ajouter un type d'animal
  et un nom de classement. Cette référence établit une cible d'événement.
  Elle ne situe aucun sprite sur la carte.
- La seule réponse à « trajectoire », 00717a10, initialise position
  (+30/+34), vitesse (+38/+3c) et type (+48), offsets hexadécimaux.
  Son seul appel direct (418120) vient de 006a2104. L'ajout qui suit
  avance la fin de huit octets, ou appelle 006a64f0 si la capacité est
  atteinte. Le pointeur de base est typé float*, donc les indices
  21c/21e/220 correspondent à +870/+878/+880. Dans 006a3608, une branche
  testant la liste vide écrit +b36 sous conditions. La branche opposée sur +b37 appelle 006a2104 si le total reste sous le seuil +a98 et le compteur +aa0 est négatif (419189). Cette fonction
  d'actualisation gère la musique de Kung-Fu Scrat et les effets des
  piranhas. 006a4980 appelle 006a4f2c (419610, 419617), qui parcourt
  ces pointeurs et appelle 00717ec0 sur chacun. Cette dernière délègue
  au visuel +8 après tests d'état. La boucle ne démontre aucun déplacement
  d'oiseaux dans le village.

## Dessin

Selon [91](91-couches.md), la liste 0 est parcourue via +100 avec appel
du slot +60. Pour les classes connues, village.rs traduit +284 dans
`map_priority`. [113](113-v1-collision.md) décrit la réinsertion 0073b768
quand la clé +274 change. `draw_order` trie les clés courantes.
Aucun des chemins ci-dessus ne relie un oiseau à cette liste, à un slot
+a8 fournissant sa clé ou à une passe indépendante. La priorité des arbres
ne peut donc pas servir de valeur de repli.

Prochaine preuve utile : identifier dans les ressources graphiques un
couple sprite/animation, puis retrouver son chargement numérique et suivre
son propriétaire jusqu'aux appels de mise à jour et de dessin.

## Deuxième enquête — neige et animations voisines

Dans la révision 62c0b17, la mention de `SNOW_FRAME` dans [119](119-village-zones.md)
est historique. Dans `loading/village.rs`, `snow` charge 17_000. Les deux
boucles de dessin utilisent des frames fixes de `ground_frames` et
`plot_layers`. La première projette la ligne et la colonne, la seconde une
position monde. Le déplacement à l'écran avec la caméra ne prouve aucun vol.

Dans le dump privé, 0052adb0 (281204–281218) appelle 0066338c lorsque
+a10 est différent de 2, 3 et 4 et +11fe8 nul. Les 14 lignes de 0066338c
(373154–373186) fournissent les indices de terrain. Le vecteur 019afad0
construit par 00661f74 traduit chaque indice en frame pour 00662680 puis
0078bf54, voir [122](122-village-parcelles.md). Aucune durée dans cette
sélection. Les appels aux frames 6, 7 et 8 juste après appartiennent
à la branche opposée sur +11fe8.

Le parseur `parse_bsprite_header` sur `meta/17_000.bin` du cache de
prévisualisation donne 18 modules, 58 frames et une seule animation.
L'animation 0 a une seule entrée, frame 56, temps brut 1, décalages
(0, 0), drapeaux 0. Elle ne contient donc ni cycle de battement ni suite
de positions. Un déplacement piloté de l'extérieur reste possible.

### Trois objets animés autour de la liste du monde

Dans 0052adb0 (281350–281380), avant 0052bde0, les indicateurs +a41 et
+a42 conditionnent le dessin par 00856964 des objets +480 et +488.
Les positions projetées viennent respectivement de +470 et +478, champ
+240. En 0051744c (276030–276104), 006e1f58 reçoit pour +480 la clé
0165c6c9 et l'indice 4 ou la clé 0165ce8c et l'indice 12. Pour +488,
la seconde paire précède le lancement de l'animation 1 par 0085664c.
Cette fonction contient aussi un son d'expansion. Ces indices seuls
ne donnent pas de nom de fichier.

Le troisième objet (+490, indicateur +a43) passe avant la liste si +954
est nul, après sinon. En 0052e054, la banque et l'indice viennent des
arguments 3 et 2, l'animation du quatrième. Les arguments 5 et 6 passent
par 0065bfd0 et 0065c000 pour le placement. En 0052e234, 008569e8 reçoit
le pas +cc0 puis 00856934 teste la fin. Aucun appel direct à 0052e054
dans le dump sous ce nom. Le temps transmis à l'animation ne démontre
pas une interpolation de la position.

Ces trois chemins ne fournissent aucune association vérifiée entre un
oiseau, une séquence graphique et une trajectoire. Le contrôle des
métadonnées porte sur 17_000 uniquement. Il ne permet pas d'exclure
un autre atlas ou une passe indirecte.

## Troisième enquête — deux oiseaux du village ordinaire

Le son identifie deux variantes de **Villager**, distinctes du circuit
QuestNPC de 006cc45c. La chaîne statique existe sans condition Flying Animals.
Son activation dans le tutoriel et l'aspect du vol restent à vérifier.

### Du son au type

Sur les cinq noms du manifeste ANIMAL, deux seulement apparaissent en clair
dans libiceage.so ARM64 et dans all.txt. Les chaînes ELF 01574788 et
01574799 correspondent aux appels 00741ed0 de 00722328 (dump 493019–493030).
Après sélection de l'animation 4 + 9 × variante sur le lecteur +110,
la branche +33c == 7 joue sfx_beaky_birdie pour +2f0 == 0 et sfx_dodobird
pour +2f0 == 1. Si cette animation est déjà en cours, la fonction attend
sa fin avant de la relancer. Ce son accompagne une réaction ponctuelle.
Il ne cadence pas le déplacement.

Le dump omet l'appelant. Dans la section .text, le seul branchement
immédiat B/BL vers ELF 00622328 est le BL en 003adf24 (Ghidra 004adf24).
En 004adf04–004adf20 le résultat de la conversion dynamique doit être
non nul. La cible chargée via ELF 01883198 se résout par relocation en
018352a0, dont le pointeur de nom à 018352a8 mène à 015747a6, RTTI
8Villager. La table virtuelle 01935180 se rattache à ce même type
par son entrée −8. Voir [90](90-marche.md) pour les slots.

Aucune occurrence littérale de sfx_divingbird, sfx_little_bird ou
sfx_hummingbird dans ces deux sources. La ressemblance avec ani_littlebird
ne prouve pas une association audio. Un accès par table reste possible.

### Du gestionnaire à la carte

- 0052e8b4 → 006e81e4 exige UI+acd, un cumul supérieur à 10000 et un
  nombre actif inférieur au plafond 006e8494. La sélection 006e8544 ou
  le recours à l'entrée du village mène à 006e8624. Sous la garde
  g_preferSDFolder, 0065d4f0 cherche une case autour de l'objet retenu.
  0065c030 et 0065c044 la convertissent en position monde.
- 006e872c transmet à 006e879c le groupe /46, l'entrée 7, la variante
  tronquée de deux fois le tirage 0072ac1c et la direction 1 (467393).
  Objet recyclé ou construit par 00721dec, le même pointeur reçoit
  la variante en +2f0 par le slot +110 (0071b12c), la position par
  0073cdfc et la direction par 0071b45c. Après activation +310 et
  insertion 00497fc8, la ligne 467504 écrit l'entrée en +33c.
  Ce sont exactement les deux champs testés par le chemin sonore.
- Slot +10, 00722068 teste +310. En 007222d4 il appelle 0071c0fc.
  Si +2b8 est non nul, 0071b508 avance en coordonnées monde +240/+244,
  teste la case par le slot +f8 et passe par 0073cdfc. En cas de refus
  il revient à +2f8/+2fc. 0071bbb4 intervient dans le choix de direction.
  Ce trajet suit la grille. Aucune altitude ne ressort de ce calcul.
- 007222dc–0072231c compare +274 au résultat du slot +a8 (0071c298)
  et rejoint 0073b768 si la clé change. Priorité +284 initialisée à 3
  par 0073b304 (511063). Dans la [liste 0](91-couches.md), slot +60,
  0071c050 projette et dessine le lecteur +110 par 00856964 avec
  opacité +280 et échelle zoom × UI+11e50 × 0,75.

### Limite pour le tutoriel

Le probe sur le cache de prévisualisation confirme 75 octets, un module
8 × 8, une frame et une animation pour 46_007. Ni les indices initiaux
3 et 12 ni les réactions 4 et 13 ne sont disponibles. Voir
[92](92-marcheurs.md) pour la garde de téléchargement et le comptage
initial. Il manque la résolution effective de /46 entrée 7 après
téléchargement et l'état des gardes au moment observé. Impossible
d'attribuer le vol observé à ces deux variantes avec certitude, ou
d'affirmer que seul l'événement peut produire des oiseaux.

## Quatrième enquête — les groupes de Critter du village

Le propriétaire écarte les Villager étudiés plus haut. La piste la mieux
étayée est le **type 0 de Critter, /58 entrée 2**. Le circuit est identifié,
l'espèce reste à établir. Adresses Ghidra ci-dessous, sauf mention ELF
(soustraire 0x100000 pour llvm-objdump). Sources privées du 30 décembre.

### Deux modes de création

- Dans all.txt, 006764f8 (387150–387231) arme le compteur +18 en ms
  avec la troncature de 0,3 × trunc(4000 × r + 3000), r fourni par
  0072ac1c. DAT_019b5747 non nul double le résultat. Ce délai concerne
  la carte entière. Il ne mesure pas l'intervalle entre deux passages
  visibles à la caméra.
- L'appel 004ac614 mène à 0067672c. Après le retour anticipé possible
  (+f56, +1ba0, 0085d0fc), le compteur perd UI+cc0. À expiration,
  le type vaut 0 sauf si le booléen lu via 019b01d8 est vrai, UI+11fe8
  nul et 3 × tirage inférieur à 1. Dans ce cas il vaut 1. Le compteur
  est réarmé même si 00676b04 refuse la création (019ac29a ou UI+b70
  non nul). Voir 387249–387277 et 387380–387410.
- 00676b04 construit **un** objet de 0x2e0 octets via 00712dec puis
  l'insère par 00497fc8. Le groupe peut tenir dans une seule animation.
  Autre chemin, 004aa9f8 appelle 00677468 qui boucle 25 fois sur le
  type 0 si les gardes le permettent (387717–387760). Il serait erroné
  de générer 25 objets à chaque expiration.
- Le compteur +8, trunc(20000 × r + 10000) avec le même doublement
  éventuel, déclenche le type 2 si UI+11fe8 est nul. 004aaa10 mène
  aussi à 00677638, cinq objets de type 2. Ce chemin utilise /58
  entrée 3, vitesse (40, 0) et animations 2 à 4 à une seule étape
  chacune. Il n'explique pas à lui seul un battement d'ailes.

### Indices graphiques sans capture

La clé 0165c6c9 contient /58 (ELF 0155c6c9). En 00712dec, type +2cc,
les types 0 et 1 chargent l'entrée 2 par 006e1f58. Le lecteur +110
reçoit par 0085664c respectivement trunc(3 × r) ou 4. Sur le cache de
prévisualisation, parse_bsprite_header de 58.pak_002 donne 7 modules,
119 frames et 5 animations. Pour chaque animation, lecture des AFrame
depuis first_aframe et des FModule de la première frame.

| Animation | Étapes | Somme des temps bruts | Modules de départ |
|---|---:|---:|---|
| 0 | 8 | 25 | 0 |
| 1 | 8 | 25 | 0, 4 |
| 2 | 8 | 25 | 0, 4, 2 |
| 4 | 4 | 40 | 6 |

La composition croissante est compatible avec une formation. Un module
ne prouve pas un individu. Aucun nom d'espèce dans ces indices.

### Translation et dessin

Le décompilateur perd la seconde coordonnée. En ARM64, 00677304–00677360
choisit selon trunc(2 × r) entre interpolation de Y et interpolation de X
sur un bord (UI+11fe8 nul). 006773a8 et 006773ac renvoient s0 et s1,
stockés en +240 et +244 par 00676bc8–00676bcc. Le couple +2c0/+2c4
vaut (120, 60) pour 0 et (60, 30) pour 1.

La vtable 01933f40 remonte par −8 au RTTI 01934040 dont le nom est
7Critter (ELF 015743dc). Les relocations comblent trois trous du dump.

- +10 → 00713788. X augmente de vx × (UI+cc0 / 1000), Y diminue de
  vy × (UI+cc0 / 1000), diviseur ELF 0155865c. Aucune case consultée
  dans ce calcul. Pour 0 et 1 avec UI+11fe8 nul, les seuils du gestionnaire
  00642fb0 (+b8 et +bc) gouvernent +2d0 puis la demande de retrait
  0073b6c8 (00713814–00713870).
- +a8 → 00713e40. La clé additionne priorité décalée de 24 bits,
  Y tronqué décalé de 12 bits et résultat de 004a4cc8 sur X tronqué.
  00712dec initialise +284 à 7 pour 0 et 1. Le chemin ordinaire de
  00497fc8 rejoint le tri décrit en [91](91-couches.md). Une priorité
  haute explique la superposition sans supposer une passe hors tri.
- +60 → 00713b44. Sous les gardes de visibilité (+2ac, slot +20,
  +2a0), 0073c1b0 projette la position. Le lecteur reçoit le miroir
  selon +2c8, l'échelle zoom × UI+11e50 puis le dessin 00856964
  en 00713d00 pour ces types.

Il manque une identification indépendante du contenu de /58 entrée 2,
les gardes effectives du tutoriel et les bornes initiales exactes de
00677468 (le pseudo-code perd des flottants). Aucun ajout au rendu.

## Cinquième enquête — profil neuf, village ordinaire

Contrôle ARM64 sur la bibliothèque arm64-v8a locale, adresses Ghidra
(ajouter 0x100000 à llvm-objdump). Pas de capture.

- 00662980 renvoie en s0/s1 la projection de (−48,18). 00663794
  projette (105,18) puis ajoute trois cellules entières sur chaque axe
  (00663844–78, relocations ELF 18843c0 et 1884288 vers 1886848 et
  188684c). Avec GRID du client cela donne (−1584,−360) et (2232,1548).
  006774b4–e4 soustrait les couples. 006775a8–bc multiplie les écarts
  par deux tirages distincts **sans** réaddition du minimum.
- 006770ac–e0 et 00677300–60 pour le renouvellement, +11fe8 nul :
  après le tirage de direction neutralisé, tirer rx, ry puis le bord.
  Si trunc(2r) vaut 1, X minimal et Y interpolé, sinon Y maximal et X
  interpolé. 007297b8 puis 0072ac1c donnent le reste modulo 100 du
  générateur 32 bits divisé par 100. 00676474 fixe +b8 à Y minimal
  et +bc à Y minimal − 170. 00713814–a0 retire sous +bc ou hors
  [−10000,10000] en X (ELF 15587b8,15743a0). 004a4cc8 = (X+128)>>8.
- 004aa9d8–f8 et 0067672c bloquent si +f56 actif ET +1ba0 présent
  ET état 5 ou 11 (0085d0fc, 0085d448). Le profil neuf initialise
  +1ba0 à zéro (all.txt 221390–97), +f56 à zéro (221564). Les écritures
  004b2600 et 004b31ec interdisent de généraliser aux autres parcours.
  +b70 passe à 1 avec 004a5568(5) et revient à zéro (239890,239677).
  0052fbe8 active 019ac29a en désactivant le profil 01986044 = 1.
  La projection locale couvre le profil 1 sans contexte externe actif.
- 019b01d8 désigne l'option des lanternes chinoises (114469–89).
  Le type 1 est donc une variante conditionnelle. 00712dec type 0
  et contrôle des **huit** AFrame de chaque animation 0 à 2 de
  58.pak_002 via aframe_index et fmodule_index : respectivement un,
  deux et trois modules à chaque étape, mêmes cinq poses, en aller-retour
  pour le premier et en opposition pour le duo. L'animation 4 utilise
  le module 6. 006e21f8 laisse /58 entrée 2 sans correction. 00713bb8–e0
  tronque le pivot, miroir nul (+2c8 nul), UI+11e50 vaut 1 (recherche 110).
  Aucun nom d'espèce requis pour reproduire le lecteur du type 0.
- 00712ed4–e0 initialise +2d0 à 255. Sous Y minimal, 00713830–58
  tronque (Y−minimum) × 255 / 170, résultat signé. 00713cf4,
  008565f4 et 008569c8 transmettent le mot. Le chemin image
  0078cb64 → 007395b8 → 00739708 ne conserve que l'octet bas.
