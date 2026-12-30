# Tranche 1 · journal de quêtes du client
Le HUD conserve 21_003 seul et P8 recharge 21_004. QuestLog::load lit les deux.
Le chemin P24 → P8 (004e5064) change seulement la phase dans le HUD initial.
QuestLog::accept sélectionne le nom et démarre son statut à l’heure injectée.
ensure_active_status démarre aussi le statut, donc contrôler la sélection avant cet appel.

21_004 et recherche 178 : les types 10/11 utilisent c comme seuil et f0=2.
P8 (006ce860) garde le format du compteur et lit le drapeau avant la progression partielle.
Le HUD injecte elapsed, temps de P0, à l’acceptation. Le journal neuf démarre sans active.
La bulle initiale reste limitée à une définition admissible unique (006c9af0, 0071eae8).

QuestLog::complete_if_finished appelle pick_active sans appliquer les conditions de 21_003.
Le client doit écarter cette sélection avant de tester les modes 1 et 2 de tutorial.rs.
Les tests injectent les définitions synthétiques par le même constructeur que les tables.
La transition exige une dépendance explicite, un niveau suffisant et une offre unique.
Les autres gardes de 006ca0c0 et le moment de la récompense restent ouverts (U038).

FirstFamily::update quitte Placement après notification 3. L’espèce vient de 21_001.
Ce placement initial (type 2) précède P24. Le compagnon adulte ne vaut pas adoption.
simulation.rs émet 10 après adoption et 11 après installation du bébé (recherche 178).
Aucun de ces appels ni collecte jouable dans le HUD. Ne pas convertir un clic en succès.
La succession testée sur statuts synthétiques ne prouve aucun délai ni affichage réel.

## Reprise après extension du périmètre
Simulation::adopt lie le succès de Nursery::adopt à 10. Un refus ne modifie aucun compteur.
Les deux appels à Simulation::placed concernent le commerce ou la pose sur la grille.
Ils ne retirent aucun bébé de la nurserie et ne prouvent donc pas l’événement 11 (recherche 178).
La capture vide (recherche 22) fixe le slot 0 disponible. Aucun délai d’éclosion déduit.

P8 conserve des légendes mises en page à l’ouverture. Une adoption ultérieure les laissait figées.
Relire la quête affichée par son nom, même après le changement de sélection du moteur.
Recomposer seulement les compteurs modifiés avec la police et la largeur déjà utilisées.
Test client avec un emplacement libre puis occupé, sans injection directe de 10.
L’événement 11 reste synthétique dans ce test. Il ne prouve aucune sortie de nurserie.
