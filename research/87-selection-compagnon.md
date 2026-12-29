# 87 — Sélection du premier habitat et achat du compagnon

Profil diagnostic market de [86](86-consigne-animal.md), sans avantage,
sans sauvegarde et sans déplacement de la proposition.

- 0073c548, bloc 0073c638, projette avec 0065bfd0, 0065c000 et
  00869bcc les coins de l'empreinte de type 0. Ordre origine, extrémité X,
  pivot, extrémité Y. 007399fc compte en parité les intersections vers
  la droite, Y minimum exclu et maximum inclus. 0073c548 écrit +2a3
  sur appui. Limiter le contrôle aux clics immobiles, même convention
  que la coche. La grille stricte et la cible unique sont déjà vérifiées.
- [80](80-tutoriel-habitat.md) et [82](82-file-habitat-animal.md)
  établissent les notifications 4 puis 5, l'achat du compagnon et les
  délais du moteur. Une fois la cible sélectionnée, retirer la bulle et
  n'accepter que P6/3. Direction 2, animation 51, décalages de 006fb520
  à 006fb558. Après débit, ne plus présenter l'achat pendant l'effet.
- 0055332c applique aux enfants le décalage calculé pour le parent par
  005536bc. Dans 19_006, parent 96 fiche 1 masque 9, facteur global 1,
  hauteur logique 640. Décalage X = Xparent × largeur / 960 − Xparent,
  décalage Y nul. Profil au repos uniquement. Cadre /28 index 2 au facteur
  HD de [78](78-dialogue-p55.md), boutons /28 index 0, icônes /24 index 4.
  Fiches 1 et 9 dans l'état +ec = 1 de 005e0850. Fiche 12 via 00543028
  et 1_000 (voir 86 et [76](76-demarrage.md)). Aucune déduction des
  autres libellés, montants affichés ou de la suite après épuisement.

## Occupants de l'habitat

Vérification ARM64 de 0070bdd0 et 0070c830 sur le profil de [82](82-file-habitat-animal.md).
La fiche 21_001 de la cible contient deux couples de ressources distincts.
L'habitat vient de +5e/+5c. 0070be70–0070bea4 et 0070bf74–0070bfa4
créent les lecteurs +328/+330 depuis +12c. Le groupe /48, entrée 0,
ne passe pas le test non signé index−1 ≤ 13 de 006e2388, donc conserve
le facteur initial 1. Pour +134 négatif, la base d'animation vient de +12e.

0070a524 incrémente le nombre de membres lorsque commence l'effet.
0070a9a0 appelle 0070b9b0. La table relative 016742a0 indexée par
nombre−1 donne 0070b9f8 puis 0070ba00. Dans les deux cas, 0070bbf8
lance base+3 une fois sur le premier lecteur. 0070a0cc–0070a164
revient à base+2 en boucle à la fin. Le second lance également base+3
(0070bb5c), avec un départ décalé par 0072ac14 et 008566b8, puis
base+2 (0070a170–0070a208). La phase aléatoire n'est pas reconstruite.
Pour ce contrôle on expose le deuxième lecteur en boucle après l'effet
7, dont la durée dans 46_000 excède le cycle entier de base+3. La
phase de cette boucle est donc approximative. Les variations ultérieures
de 0070ade8 ne sont pas couvertes.

0070cbb0 parcourt les quatre rangs à partir de 1. 0070c830 utilise
0070b34c pour la position puis 00709ea8 pour le miroir. Dans la branche
sans autre habitat de 0073b94c, utiliser la première frame de l'animation
du modèle, FModule de rang membre−1. 0078b8a0 et 0078b8e8 multiplient
les coordonnées signées par le facteur du sprite puis arrondissent
vers le bas. 0070b4b4–0070b4ec ajoute les deux composantes fois zoom
et UI+11e50 au pivot projeté de 0073c1b0. Sans retournement, 00709fd0
lit le bit bas du FModule via 0078b644. 0070ca20–0070ca5c applique
la transformation 2 si ce bit est actif, et la même échelle de caméra.

## Zoom et choix de carte

Le rectangle bleu à droite est reproductible pendant l'attente de zoom
en 1280 × 720. La jointure start.data → 21_001 identifie ld_water à
(16,−24), sprite 606, animation 0 de 58.pak_006. La projection des bornes
des entrées de cet atlas ne laisse que cet objet dans le champ initial.
0066545c teste quatre noms exacts dont ld_water. En 0073bc64, le marqueur
+141 non nul force le retour vrai en 0073bd34. 0073be98 poursuit alors
le dessin. Ce test ne justifie donc pas de masquer l'eau.

003c8280–003c8368 initialise les premières chaînes de 019ab770.
004bba68 et 004c9834 indexent ce tableau par pas de 24 octets.
004bb840–004bb8c0 et 004c4404–004c4480 sélectionnent UI+a10.
Hors monde alternatif, on part de 1 (start.data). 006869b0 saute à
00834544, qui cherche la clé d'indice donné dans 019ce148 et teste
l'octet +38 de l'entrée trouvée. 003e6edc–003e6fc8 donne les noms.

- 19, FirstUpdateMap, sélectionne 2 (start_update.data).
- 20, FirstUpdateBiggerMap, sélectionne 3 (start_update2.data).
- 21, FirstUpdateMap3, sélectionne 3 ou 4 (start_update3.data pour 4)
  selon la garde supplémentaire de l'appelant.

0050b4b4–0050b4fc marque ces clés lors des mises à jour correspondantes.
Aucune des trois variantes ne porte la même entrée ld_water isolée.
Cela ne prouve pas quelle variante charger sur profil neuf. De plus le
dessin direct du sol de [79](79-hud-habitat.md) dépend de cet indice.
Les 759 placements de start.data ne contiennent pas les marcheurs.
La méthode de tri Villager 0071c298 est décrite en [26](26-village-rules.md),
mais ne prouve ni le point d'apparition ni la trajectoire.

## Contrôle local

Diagnostic market, langue 1, Xvnc privé 1280 × 720. Depuis le logo,
six répliques, menu, boutique, bande verte, coche. Un occupant visible
pendant la consigne. Clic hors cible sans effet, puis clic sur le sol de
l'habitat et sur la fiche 3. Deux occupants visibles et passage à
Exhausted après le délai, débit local unique du compagnon, sans écriture
de sauvegarde. Comparaison avec les captures privées de la version modifiée,
sans prendre ses soldes comme référence. Le panneau ne comporte pas encore
le titre, le prix, les légendes secondaires et les valeurs de production.
Les effets visuels et le départ décalé du deuxième lecteur manquent.
Aucune conclusion sur la montée de niveau ou la fin du tutoriel.
