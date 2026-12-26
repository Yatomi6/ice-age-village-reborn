# 32 — Du temps injecté à la pose BSPRITE

## Sources et portée

Analyse statique AArch64 de libiceage.so, SHA-256
`4b3b342b8ac7350ce78d8792362a09612e9d563811ea0a4fa003cbbe7f94d037`.
Projet iav copié dans `~/tmp/ghidra_proj_r1`, analyzeHeadless avec
`-process libiceage.so -readOnly -noanalysis`, scripts Info, ListFns,
DecompAt et DecompXrefs de tools/ghidra. Adresses Ghidra = VA ELF + 0x100000.
Contrôle des accès, branches et retours flottants par llvm-objdump.
Confiance élevée pour les opérations et offsets ci-dessous, moyenne pour
les rôles inférés et l’unité ms. Aucune mesure sur appareil.

## Du fichier aux tables

0x788b88 contrôle la magie. Le chargeur sépare les colonnes du
[format v5](05-bsprite-v5.md). Offsets relatifs au sprite.

| Entrée | Colonnes en mémoire | Preuve |
|---|---|---|
| Anim | +0xe8 nombre u8, +0x230 début i16 | 0x78ac2c, 0x78ad70–90, 0x78b62c |
| AFrame | +0xf8 frame, +0x100 durée u8, +0x118 flags, +0x60/68 déplacements i16 ou +0x108/110 i8 | 0x78a770, 0x78b60c, 0x78be3c–88 |
| Frame | +0x98 nombre u8, +0x1f0 début i16 | 0x78a51c–3c, 0x78bf88 |
| FModule | +0xc0 module, +0xe0 flags, +0x208/210 déplacements i16 ou +0xc8/d0 i8 | 0x78b684, 0x78c64c |

Anim consomme quatre octets, ignore l’octet 1 et lit le début aux octets
2–3. Idem pour le préfixe de Frame. Une position locale k sélectionne
début + k. 0x78b60c borne k négatif à zéro pour la durée seulement.
Les deux indices compacts valent `octet | ((flags >> 6) << 8)`.
Exception 0x78b684 et 0x78c654 si +0x31d actif, frame ≥ 2 et rang ≥ 1,
le module devient frame − 1 (cohérent avec [25](25-glyph-mapping.md)).
Si +0x2bc est positif ou nul, 0x78c64c applique ensuite une table de
remappage via +0x20.

Contrôle local reproductible, confiance élevée sur ce lot uniquement.
Parcourir les .bin de ~/iav-cache/meta avec magie DF 05 et flags
0x284d8d31 ou 0x28090d39, suivre les sections de 05, compter les durées
nulles et les indices reconstruits ≥ nombre de frames. Sur 148 fichiers,
2 079 animations (aucun compte avec octet haut non nul), 21 907 AFrames,
zéro durée nulle, 23 références hors plage. Ne pas supprimer leur temps.
Le parseur Rust actuel réduit les indices longs à u8 et lit les offsets
courts sur un octet sans signe. Le modèle vise les deux variantes ci-dessus.

## Lecteur principal

- 0x8563cc et 0x856494 copient quatre entiers depuis 0x167d230
  (offset fichier 0x157d230) à +0x24..30, soit reliquat 0, opacité 255,
  compteur 1 et multiplicateur 33. 0x856440 ne fixe pas ce dernier.
  0x8568e8 multiplie la durée par +0x30. Le delta vient par exemple
  de +0xcc0 à 0x52cd14. 33 unités par tick ne prouve aucun taux d’écran.
- 0x85664c redémarre si terminé (+0x35), animation différente (+0x1c)
  ou forçage. Pour une animation valide non vide, rang +0x20 et reliquat
  +0x24 repartent à zéro. +0x2c reçoit passages demandés moins un.
  0x8566b8 réduit un rang positif modulo la longueur et peut remettre le
  temps à zéro. 0x856794 permet un départ pseudo-aléatoire.
- 0x8569e8 ignore un lecteur terminé ou un numéro négatif. Ajout du
  delta, puis tant que le reliquat atteint la durée, soustraction et
  avance. Au dernier rang, compteur positif décrémenté, négatif conservé
  (donc demande 0 illimitée), zéro marque la fin sans changer de rang.
  0x856964 dessine encore ce rang. Une durée initiale nulle entraîne
  une trace et un retour animation/rang à zéro (0x856a1c–34).
- Autre chemin 0x553f9c–0x554058, état local i16, seuil durée × 40,
  une avance avec remise à zéro sur la branche ordinaire. Les modes
  terminaux 2 et 3 divergent. Ne pas appliquer la cadence 33 partout.

Le modèle Rust échantillonne le lecteur principal depuis un départ au
rang zéro, avec temps écoulé explicite et passages non négatifs. Division
par cycle au lieu de rejouer chaque delta. La fin conserve la dernière
pose. Pour éviter les boucles sans progrès, rejet des durées nulles et
des plages invalides. Une cible absente est signalée sans indexation.
Pas de tirage implicite, de lecteur secondaire ni de simulation du
débordement du compteur de temps signé.

## Transformations

0x8565dc et 0x8565ec fixent position +8/+12 et échelles +16/+20.
0x85686c convertit les codes 0..7 en flags internes 0,2,1,3,5,4,7,6.
0x856964 appelle 0x78bdb4 avec pivot nul. Par axe, ajouter à la position
le déplacement AFrame multiplié par l’échelle de cet axe puis par le
facteur sprite +0x254, en inversant le signe si le parent réfléchit cet
axe (masques 1 et 2). Pas d’échange des axes à cette étape.
0x78bec8–d0 combine parent XOR (flags AFrame & 15).

0x78bf88 parcourt les FModules, avec filtrage possible (+0x310).
0x78c64c place le rectangle local (x,y,w,h) avant la combinaison XOR
du quartet bas du FModule à 0x78c7f0. Avec X = flip horizontal,
Y = flip vertical, les décalages avant échelle et translation sont

| Masque 4 | horizontal | vertical |
|---|---|---|
| absent | X ? −x−w : x | Y ? −y−h : y |
| présent | Y ? y : −y−h | X ? −x−w : x |

Le quart de tour est horaire en repère écran à y descendant. Le bit 3,
les UV finaux, les palettes et le filtrage ne sont pas modélisés.

## Village et caméra

Vérification de [V1](26-village-rules.md). 0x7152ac–d4 stocke la case
i16 +0xe0/e2 et la projection +0x240/244. 0x65bfd0 et 0x65c000 calculent
A(x−y), B(x+y). 0x65bfe4 et 0x65c014 tronquent les résultats f32 vers
zéro. 0x65bf68 et 0x65bf9c tronquent X/C+Y/D et Y/D−X/C. Valeurs initiales
C,D,A,B = 48,24,24,12 à 0x1986848..54 (fichier 0x1876848), modifiables.

0x65c058 passe la projection à 0x869bcc via le pointeur 0x1982358.
Les deux registres flottants retournent (monde − origine) × zoom + ancre,
origine +0/+4, zoom +0x38, ancre +0x50/54. 0x869bf8 utilise les demi-
dimensions entières de fenêtre pour le chemin inverse. Leur égalité
avec l’ancre en toute circonstance reste à vérifier.

0x52fd10 choisit la liste +0x1de8 par couche +0x260, avance via +0x100
tant que la clé signée courante est strictement inférieure, puis insère
avant les égaux (précédent +0x108). Clé +0x274 si bit 0 du quatrième
argument, sinon virtuelle +0xa8. 0x71c298 tronque la projection stockée.
0x73dd6c renvoie zéro pour p = −1, sinon reprojette la case augmentée
de +0x248/24c. Les deux utilisent p à +0x284 et, avec 0x4a4cc8,
`(p << 24) + (Y << 12) + ((X + 128) >> 8)`, i32 modulo, décalage signé.
L’ordre global des couches et le cadrage dynamique restent à mesurer.
