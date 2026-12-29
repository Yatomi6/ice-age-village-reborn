# 82 — Première ouverture, de la boutique à la sortie de la file

Suite des notes [80](80-tutoriel-habitat.md) et [81](81-marche-placement.md).
Profil de contrôle local sans sauvegarde, sans événement, sans avantages
VIP actifs et sans prix distant. Adresses Ghidra de libiceage.so ARM64.
La composition complète des panneaux reste ouverte (U030).

## Fonds et validation

0048c6b4 appelle 0048cf6c. Les deux branches de UI+4c0 passent par
00834d80 puis 0080834c. L'exécution isolée du lecteur natif 00808484
sur ses deux arguments dans 0080834c donne 5000 et 20 pour les cases
0 et 1 du portefeuille. Mesure sur le binaire local, retour ARM64
vérifié. Aucun solde provenant d'une sauvegarde de test. 00642e34
construit via 006ad54c avec +108 à 100 % (0x42c80000). 00668864
lit les prix de 21_002. Pour l'offre en pièces, 004d1da8 passe à
004d5a1c, 008087d0 vérifie le solde après application du delta.
En l'absence de modèle homonyme déjà posé, 004d5868 renvoie -1.
La condition de famille de 006adef0 échoue aussi pour -1.

004a9328 construit UI+4e8 via 00647410. Les vecteurs de /24 entrée
4 sont 59,60,61 au repos, 321,322,323 appuyés et 397,398,399
désactivés. 004aa6ac associe le premier à 004dcc38, le deuxième
à 004dc8f8. 006f0a28, option 2 de 004d6b48 pour UI+a30 nul hors
tutoriel spécialisé. 006f0604 dessine la frame 58 sous le bouton
central. 006f0d04 calcule X en retranchant la largeur du premier
puis la moitié du dernier, Y avec le premier rectangle du bâtiment
(0078baac) et 1,5 hauteur du premier bouton, espacement 10 au
facteur un. Coordonnées centrées par 006642c0 avec masque 3.
Le profil se limite au cas sans recadrage des bords.

Le slot +b8 de 019341a0 (relocation 01934258) pointe sur 0071538c.
Pour l'origine inchangée il exige une empreinte libre, 0065d178,
option 1 de 0073b570 (ajout 0x10 si bit 4). 004dcfd0 teste les
fonds sans les débiter pour type 0. 00666b94 met +e4 à zéro,
00643140 copie dans l'objet à +8, soit +ec nul. 0049814c reçoit
son dernier argument nul. 004dd404 arme la pose.

## Deux effets, deux moments de débit

00709fec, 00709b84 et 0070a9c4, voir note 81. 007c59d8 initialise
+218 et +220 vides. Au passage 0 → 1, 0070a5f0 puis 0070a630 débitent
le prix +34 en devise +6c dans le profil ordinaire. 0085664c écrit
nombre de lectures moins un en +2c. 008568e8 et 008569e8 avancent
de durée en durée et activent +35 après la dernière. Le lecteur +118
joue une fois /46 entrée 0, animation 2 pour le premier animal,
7 pour le second. 006fb7f8(5) est conditionné par le type Animal,
UI+a30 et UI+ab9 nuls. Il est donc sans effet sur Habitat. Le 3
suivant déclenche le délai de la première entrée.

006fb440 cible le premier habitat accessible de la liste non terminale.
0073dae4 vérifie bornes (0065d268) et bit 0x400. Le contrôle n'accepte
que le profil avec une seule cible de type 0. 0073c548 projette ses
quatre coins, 007399fc compte les intersections. Pour la caméra,
0078b968 lit la hauteur du module de rang 4. 00709fec vise le pivot
moins cette hauteur fois UI+11e50 et 006fb440 multiplie ce décalage
par 1,5. 006f6d24 utilise 0167111c (200) fois zoom et UI+11e50.
Le banc ne montre que les cadrages terminaux.

004b0a30–004b0a84 ouvre P6 et émet 4. 005e0850 cas 6 choisit
la frame 71 de la fiche 1 pour +ec inférieur à 4 en monde normal,
et +ec + 92 pour la fiche 9. 19_006 donne le bouton 3 et le parent
96. 004e1838 vérifie P6/3. Pour +ec égal à 1 en pièces, 004e2368
appelle 004e2bd0. Celui-ci applique 0049ab18 (21_000 clé 798)
puis 0049ac34 (007fe054 somme vide sans avantages), contrôle
008087d0 et débite immédiatement via 004e2e04. 004e2e64 réarme
0070bd80. L'événement 5 vient ici de la fin de l'effet, pas de
l'ouverture de la confirmation du cas 8 en 004af21c. 006fb360
termine ensuite la deuxième entrée selon la note 80. Aucun autre
tutoriel ni retour vers un HUD complet n'est déduit de cette sortie.

## Coquille du marché sous la cible P19

Le rendu P19 suit maintenant la table `19_013` sous sa surcouche `19_019`.
Le sous-ensemble implémenté est limité aux fiches P13 statiques visibles
2, 48–52, 56 et 57, dans l'ordre `55e500`, et aux titres des fiches 53/54
résolus par `MessageInventory_Title` et `MessageCollection_Title`. Le cadre
de texte utilise l'atlas `1_005`; l'ajustement à la largeur reprend
`0053f500` (échelle nulle → mesure `0053f6d8` → largeur/mesure si dépassement).
Le cache fournit les fiches et les glyphes.

Les articles des fiches 10–45 restent masqués dans cette implémentation.
Leur ordre et leur visibilité dépendent de la liste runtime produite par
`006aea64` et triée par `006afecc`; afficher un ordre de `21_002` ou choisir
un rang localement ne reproduit pas ces écritures. La couche P19 ne prouve
pas le contenu de la carte d'article sous le surlignage. La grille de
boutique reste donc incomplète et le parcours d'achat/pose/Animal n'est
pas encore branché de bout en bout.

## Vérification de la liste P13

Le cas 13 de `00621a90` appelle `006aea64` avec les trois critères entiers
à `-1` et les indicateurs à zéro, copie le vecteur dans `UI+0xff0`, puis
calcule `UI+0x1120` (nombre de pointeurs) et `UI+0x1128` (compteur de
résultats de `006ae098`). Il passe ensuite par le tri `006afecc`. Cette
source confirme que la liste n'est pas une tranche contiguë de `21_002`.

`006aea64` parcourt la liste runtime du gestionnaire `+0x78..+0x80`, résout
chaque entrée par son nom, puis applique entre autres des tests de possession,
de date, de visibilité, de niveau et de disponibilité. `006ae098` relit la
définition; selon son octet `+0x143` et ses champs `+0x3c`, `+0x64`, `+0x66`,
il compare le seuil au niveau joueur `+0x280` ou `+0x308` et à l'état
`+0xa37`. `006afecc` ordonne les entrées par seuil atteint, résultat de
`006b2064`, puis valeur signée `+0x30`. Les origines runtime de ces champs
et le contenu final de la liste au premier lancement ne sont pas établis.

Conséquence : `ani_sloth` est bien la cible de la branche tutorielle
`006faf54`/`004951e8`, mais son index visuel parmi les fiches 10–45 ne découle
ni de `21_002` ni de cette branche seule. Aucun index n'est donc rendu ou
cliquable par approximation. Le rendu P13 reste explicitement derrière
`REBORN_HUD_PREVIEW=market`; le parcours normal ne présente pas cette coquille
comme le vrai panneau.
