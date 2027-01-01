# 269 — P19, achat suivant d’une espèce

Lecture du dump ARM64 local, adresses Ghidra. La branche de pose décrite
dans [262](262-achats-animaux.md) ne suffit pas à décider de l’achat.

## Catalogue

Dans 00621a90, la branche ordinaire et le cas 10 appellent 006aea64
avec le sixième argument nul. Pour un modèle de type 0, 006adb84 écarte
le stock de 0069d9d0 puis interroge 0062ce18. Comme 004d5868, ce dernier
parcourt les objets de +1de8, lien +100, compare le nom +18 et distingue
modèle inconnu (−2), absent (−1), présent (0) et complet (1 si +ec > 3).
0062ce18 fournit aussi l’effectif que le filtre reporte sur le modèle.

Absent, le modèle reste candidat. Présent avec un à trois occupants,
il reste candidat sauf si 006704f8, 00670618 ou 00670738 trouve son nom
en incubation, prêt ou expiré. Le test du filtre exige un effectif positif
pour cette exclusion. Une famille complète est exclue. Les sections,
verrous et bonus restent ceux de [261](261-boutique-verrous.md) et 262.
La carte conserve la clé loc_key de 21_001 et la monnaie +6c de 21_002.

## Validation

004d5a1c relit 004d5868 et 006adef0, applique 0049ab18 puis 0049ac34
au prix du membre (+ec, 21_000 indices 798 à 800) et vérifie 008087d0.
Après contrôle du solde, nouvelle recherche de l’habitat et des nids.

- −1 autorise la pose. 0070bdd0 donne le premier occupant.
- À un occupant sans œuf, 004d65a0 appelle 0070bd80 sur **l’objet
  trouvé**, débite par 008085cc et ferme P19. Effet 7 du couple.
- À deux ou trois, 006adef0 vérifie aussi l’absence du nom dans les
  nids. 004d6634 appelle 00670858. Le succès débite et ouvre P30,
  l’échec ouvre P30 avec MessageBreedingMenu_Full.
- Un œuf détecté à la validation conduit à P30 avec
  MessageAnimalAlreadyBreeding (004d6174), sans nouvel achat.

La naissance libère le nid avant la fin de l’arrivée (0067172c,
0070bd80, [268](268-achats-bebes.md)). Dans le client le compteur est
mis à jour en fin d’effet. Ne pas réutiliser cette place entre les deux
événements ni additionner les lecteurs visibles à l’effectif.
