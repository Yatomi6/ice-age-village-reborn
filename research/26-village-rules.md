# V1 — Grille et ordre du village

Analyse statique ARM64 du 26 décembre 2026. Adresses virtuelles Ghidra
(base 0x100000), offsets en octets. Vérification des branches avec
`llvm-objdump -d --adjust-vma=0x100000` sur la bibliothèque locale
(SHA-256 4b3b342b8ac7350ce78d8792362a09612e9d563811ea0a4fa003cbbe7f94d037).
Confiance élevée pour les lectures, opérations et comparaisons ci-dessous.
Les interprétations fonctionnelles sont signalées séparément. Aucune capture.

## Entrées AMZ et dimensions

- `~/iav-cache/amz/tile.data` fait 506 octets, 22 lignes CRLF de 11
  entiers séparés par des espaces, seconde moitié à zéro. 0x65a9c8 passe le
  texte à 0x65ac5c. Après découpage LF, le lecteur exige 0x2b8 octets
  de chaînes de 24 octets, soit 29 entrées. Il retire celle d'indice 14
  puis lit deux groupes de 14 lignes, séparateur espace. Le premier
  alimente des entiers (+0x08), le second des bits (+0x20, vrai si valeur
  égale à 1). Le fichier local ne remplit pas ce contrat. La branche de
  repli appelle 0x662544 et 0x6625bc et marque le chargement terminé.
- `collision.data` contient exclusivement 4 900 caractères ASCII 0.
  En 0x65ab40, lecture de la taille entière puis libération sans décodage.
  Déduire une grille active de 70 × 70 de cette longueur serait injustifié.
- 0x487fc4 et 0x48c754 passent deux fois 98 au constructeur 0x65bd30.
  Le monde référence la grille à +0x458. Largeur et hauteur signées à
  +0x90 et +0x94, début du tableau de mots u32 à +0x48. 0x65bdbc initialise
  chaque mot à 0x401. 0x4c6014 enlève ou pose 0x400 par rectangles de
  7 × 7 avec création du visuel de verrouillage. Interprétation forte
  de ce bit comme terrain verrouillé. 98 / 7 = 14 parcelles par axe.
  Le passage des anciennes coordonnées de fichiers de village aux cases
  reste à établir.

## Occupation

0x65e234 vérifie 0 ≤ x < largeur et 0 ≤ y < hauteur puis lit le mot
d'indice x + largeur × y. Son diagnostic identifie les bits suivants.

| Masque | Sens |
|---|---|
| 0x01 | vide |
| 0x02, 0x04 | occupation au sol, en hauteur |
| 0x08 | coin de clôture |
| 0x10, 0x20, 0x40, 0x80 | collision joueur, animal, objet, temporaire |
| 0x200 | décor (diagnostic distinct 0x65cae0) |
| 0x400 | verrou de parcelle (voir ci-dessus) |

0x65ce10 fait un OU avec le masque puis retire le bit vide si le résultat
dépasse 1. Il écrit aussi 1 à +0x9c. 0x65ce74 efface les bits demandés
et remplace zéro par 1. Aucun compteur par occupant. 0x65ced4 et 0x65cf68
parcourent [x,x+w[ × [y,y+h[ ligne par ligne, ignorant les cases externes.
En 0x73bdf4, si l'octet objet +0x2ab est nul, pose aux coordonnées i16
signées +0xe0 et +0xe2, dimensions +0x288 et +0x28c, masque +0x290.

## Placement

- 0x65d0d4 et 0x65d178 renvoient vrai dès une intersection non nulle
  avec le masque effectif. Celui-ci vaut `masque | 0x606` si la surcharge
  vaut -1, sinon la surcharge seule (même zéro). Mode strict (argument 7
  du rectangle à 1) bloque aussi si x ou y négatif, x+w > largeur ou
  y+h > hauteur. Mode 0 ignore l'extérieur. Une étendue nulle ne visite
  aucune case. Les calculs Rust élargissent les sommes pour éviter le
  débordement sur entrées synthétiques.
- 0x71538c exige, si +0x2c0 est actif, la correspondance avec +0x2b8
  et +0x2bc, puis inverse le résultat strict sans surcharge (0x715420).
  0x7152f4 emploie au contraire le mode 0 avec surcharge.
  0x73b570 prend le type issu de 0x665054. Pour 0x5e le masque est
  0x802, pour 0x5d il vaut 0x400, pour 2 il dépend de l'octet signé
  +0x144 (0x65e390, table u32 à 0x1665c40, indices 0 à 7, sinon 0).
  Autres types 0x46. L'option active ajoute 0x10 si 0x04 est présent.
  Une référence nulle produit 0. Le moteur reçoit les masques en entrée.
- 0x65d4f0 cherche la première position libre en mode strict. Limite L
  passée en argument, -1 devient 100. Pour i de 0 à L exclu, puis j de
  0 à L **inclus**, essais (+i,+j), (-i,+j), (+i,-j), (-i,-j) autour
  du point initial. Les deux premiers exigent aussi x+j ≥ 0 (singularité
  pour une origine négative). Échec (-1,-1) si L ≤ 0 ou aucun candidat.
  Cette recherche privilégie la colonne, sans minimiser la distance.

## Projection et tri

0x7152ac–0x7152d4 stocke les coordonnées de case et la projection
flottante +0x240, +0x244. 0x65bfd0 et 0x65c000 donnent X = A(x−y),
Y = B(x+y), A et B lus à 0x1986850 et 0x1986854. 0x65bf68 et
0x65bf9c calculent en f32 puis tronquent vers zéro X/C + Y/D et
Y/D − X/C, C et D à 0x1986848 et 0x198684c.

0x52fd10 choisit la tête dans le tableau +0x1de8 par couche (objet
+0x260). Dans cette liste, suivant +0x100 et précédent +0x108, il
avance tant que la clé signée entrante est strictement supérieure à
la clé courante. Il insère donc **avant les égaux**. Clé à +0x274 si
le bit bas du quatrième argument est actif, sinon méthode virtuelle
+0xa8. 0x551a78–0x551ad8 déclenche une réinsertion en mode virtuel si
Y dépasse celui du suivant ou est inférieur à celui du précédent.
L'égalité seule ne déclenche rien. Confiance moyenne sur le rôle de Y
dans le rendu global. L'ordre de parcours des couches reste à vérifier.

### Clés virtuelles vérifiées

Confiance élevée. Les relocations ELF AArch64 `.rela.dyn` permettent de
relier la RTTI (pointeur à vtable−8, nom à RTTI+8) au slot +0xa8.
Les adresses indiquent le début des méthodes de la table, base incluse.

| Classe | Vtable | Méthode |
|---|---|---|
| Building | 0x1933ca0 | 0x73dd6c |
| Producer | 0x1934b00 | 0x73dd6c |
| ResourceElement | 0x1934d90 | 0x73dd6c |
| Road | 0x1934ee0 | 0x73dd6c |
| Villager | 0x1935180 | 0x71c298 |

Avec p = entier à +0x284, la clé vaut en arithmétique i32 modulo 2³²
`(p << 24) + (Y << 12) + ((X + 128) >> 8)`. Le décalage à droite
est signé (0x4a4cc8). Deux abscisses distinctes peuvent donc donner
la même clé.

- 0x73dd6c renvoie directement 0 si p = −1. Sinon u et v sont les
  coordonnées i16 +0xe0 et +0xe2 augmentées des décalages f32 +0x248
  et +0x24c. X = tronc((u−v) × A), Y = tronc((u+v) × B) en f32
  (0x65bfe4 et 0x65c014). Valeurs initiales ELF A = 24, B = 12,
  C = 48 et D = 24 (offset fichier 0x1876848, ordre C,D,A,B).
  L'API prend les facteurs en entrée pour accepter les valeurs runtime.
- 0x71c298 tronque directement les flottants +0x240 et +0x244 vers
  zéro sans branche spéciale pour −1. Les autres classes restent à tracer.

### Détail du repli de terrain

0x662544 remplit d'entiers nuls les 14 lignes du premier tableau.
0x6625bc écrit chaque bit du second selon le test de reste modulo 2
égal à 1 sur un appel à 0x72ac14. Ce dernier appelle 0x7297f4 avec
0x7fffffff. L’état u32 à 0x19b4ad0 suit la récurrence
`s = (1664525 × s + 1013904223) mod 2³²`, puis le résultat est
`s mod 0x7fffffff`. La graine et les appels antérieurs restent inconnus.
