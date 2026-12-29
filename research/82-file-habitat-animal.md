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

## Origine des offres P13

Le remplisseur du vecteur global est maintenant localisé. `006ad54c`, appelé
par l'accesseur `00642e34`, initialise vides les bornes `+0x78/+0x80`.
`00834e44`, appelé depuis `0048d4fc`, demande le flux index 2 via
`0049f9fc(..., 2)`, puis appelle `006ae2c8` → `006ae35c`. `006ae2c8` passe
le flux au parseur `006681ac`; `006ae35c` ajoute les enregistrements à
`+0x78..+0x80` et remplace un élément existant quand le nom correspond.
Le flux index 2 est la table APK `21_002`. Cela établit l'origine des
définitions d'offres, pas le contenu final présenté dans P13.

La personnalisation est distincte : `004b8598` teste le fichier
`IceAgeMarketPrices` par `004b86d4`, puis réinjecte son flux par le même
`006ae35c` avec le mode étendu. `004b55e0` montre la lecture du même nom de
fichier. La présence de cette surcharge dans une installation neuve n'est
pas déduite de l'APK; la liste affichée exige encore les filtres de
`006aea64`, le tri `006afecc`, et la correspondance vers les slots P13.

Le writer des clés/counts de slots est `00494a90`, appelé à l'ouverture par
`004945ec` et lors des changements de page par `006e1844` (case `0x22`). Il
vide les vecteurs `UI+0x1050` et `UI+0x1068`, obtient une collection par
`0069eaac`, copie jusqu'à douze clés à pas `0x18`, puis remplit le compteur
correspondant par `0069dc4c`. L'origine et le contenu initial de la collection,
ainsi que son lien avec la liste triée de `006aea64`, restent inconnus. Le
calcul du rang est précisé ci-dessous. La
chaîne `00621a90 → 005f1edc → 004db994` est distincte : elle copie des
pointeurs vers `UI+0x1008` et met à jour les flags de `UI+0xfa8`; aucun lien
de ces trois fonctions vers `UI+0x1050/+0x1068` n'a été établi.

Précision du callback d'ouverture `004945ec` : après ses gardes, il parcourt
la collection de `0069eaac` et cherche `ani_sloth` pour l'objet actif dont
le type dynamique vaut 3; la branche type 2 cherche `deco_sign`. L'indice
trouvé est aligné sur le pair inférieur (`index & ~1`) et transmis à
`00494a90`; si la clé est absente, l'indice reste à zéro. Le writer place
ensuite les deux clés précédentes aux slots 0/1, la clé d'indice aligné au
slot 2, puis les clés suivantes aux slots 3–11 si
`00475988` valide leur définition. Cela prouve comment la cible tuto est
amenée dans la page courante, mais pas les clés voisines ni le rang runtime.

`0069eaac` choisit un arbre du gestionnaire `+8` avec l'octet `UI+0x11fe8`.
Quand cet octet vaut 0, les clés du nœud sont copiées sans le filtre de modèle;
dans l'autre mode, la fonction résout le modèle et filtre selon le premier
short `+0x1a` de la liste à `+0x70`. L'ajout d'une clé à l'arbre passe par
`0069f598`. Ses callers comprennent des chemins de lecture de données, dont
`006b96d0`; l'origine de l'arbre pour un profil neuf et son contenu à
l'ouverture de P13 restent à établir. Cette collection est distincte de la
liste triée produite par `006aea64`.

Le profil neuf suit `0048cf6c → 00834d80(p, 0) → 0078373c → 007838e4`.
`007838e4` écrit `1` à `Player+0x278` et vide le vecteur de noms
`Player+0xe8..0xf0`; `0080834c` initialise les champs de portefeuille.
Ces écritures sont sourcées, mais leur correspondance exacte avec les
lectures de niveau/possession de `006aea64` et leur valeur après le reste du
démarrage ne sont pas établies. Elles ne suffisent donc pas à calculer le
rang de `ani_sloth`.

Conséquence : `ani_sloth` est bien la cible de la branche tutorielle
`006faf54`/`004951e8`, mais son index visuel parmi les fiches 10–45 ne découle
ni de `21_002` ni de cette branche seule. Aucun index n'est donc rendu ou
cliquable par approximation. Le rendu P13 reste explicitement derrière
`REBORN_HUD_PREVIEW=market`; le parcours normal ne présente pas cette coquille
comme le vrai panneau.

## Sortie native après épuisement

`004b0a30` n'est pas une entrée de fonction : c'est une branche dans le code
qui ouvre P6. L'assembleur vérifié autour de `004b0a28–004b0a54` lit `UI+0xa30`.
Quand ce champ vaut zéro, les arguments du panneau sont `6, 0, 1`; sinon le
premier argument devient `0x55`. Le chemin appelle `00497640`, puis transmet
l'événement `4` à `006fb7f8`, `006fada8` et `006fd908`. Cela confirme la branche
P6 pour le profil tutoriel, sans identifier à lui seul tous les rappels du
panneau.

À la sortie de la file, `006f6aac` met `UI+0xa30` à un si le niveau est
inférieur à 2, appelle `004cc21c` puis `004b5114`, et remet l'index courant à
`-1`. `004cc21c` appelle `006f69ac` et ferme via `004bcc38(UI, 3, 0)`; le champ
`UI+0x11ff6` n'est posé que sous sa condition de niveau. `004b5114` peut
retourner avant toute sauvegarde si `00642ca4()` n'est pas vide, `UI+0xf56`
est actif, la clé `Breeding1` est présente ou `UI+0xaba` est actif. Sinon il
construit l'état sauvegardé, choisit `IceAgeMap` ou `IceAgeDinoMap` via
`UI+0x11fe8`, puis appelle `0048d4fc` et `004b6fec`. La fin de file a donc des
effets conditionnels de sauvegarde; elle ne se réduit pas à masquer la bulle.

L'adresse `004b0a30` est documentée comme bloc d'instructions, pas comme
fonction décompilée. La sortie complète de `004b5114` est dans les journaux
Ghidra privés; les conditions exactes du profil standard restent à vérifier
avant de relier cette branche dans le client.

Pour P6, `19_006` fournit 23 fiches; le cas 6 de `005e0850` prend la frame 71
de la fiche 1 pour l'objet ordinaire avec `+ec < 4`. Cette fiche de layout est
sprite 202/frame 71 à l'origine `(480,445)`, rendue depuis `28_002`; les fiches
liées au sprite 200 utilisent `28_000`. Les actions localisées de P6 comprennent
`MessageContextButtonPutAway`, `Move`, `Buy`, `ChangeHabitat`, `BabyReady`,
`BabyBreedInProg`, `Complete` et `BabyRecover`. La visibilité dépend du type
et de l'état de l'objet ainsi que de drapeaux natifs. Le lien entre les lignes
type 7 de `19_006`, ces clés, la police et les actions visibles pendant le
tutoriel n'est pas établi; `24_011` manque du cache extrait. Un rendu statique
des lignes et sprites ne suffirait donc pas à valider le panneau P6.

Dans la branche ordinaire de `005e0850`, le texte d'un widget prend la clé
numérique `0x47` (ou `0x48` si `UI+0x11fe8` est non nul) quand `+ec < 4` ou
quand `Player+0x362/+0x363` sont tous deux nuls. Un autre widget prend
`+ec + 0x5c`, soit `0x5d` pour l'état 1. La correspondance de ces nombres aux
libellés visibles de `19_006` n'est pas démontrée. La branche `+ec == 4`
utilise d'autres conditions et ne peut pas être appliquée à l'objet du tutoriel
sans preuve de son état effectif.
