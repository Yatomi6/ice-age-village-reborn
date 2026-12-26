# Progression locale Reborn

Extension propre au client, version 1. Le fichier JSON <carte>.reborn.json
accompagne la carte dans le répertoire de sauvegarde. Il stocke le solde,
le niveau, les XP, les glands, les tâches validées et les pièces récoltées
par quête. Le CRC32 des octets de la carte permet de détecter un remplacement
accidentel. Le profil existant reste prioritaire pour niveau, XP et glands.
Aucun champ inconnu de la carte ne reçoit ces valeurs.
Le solde initial de 500 est un réglage historique du prototype, sans validation.
Les tâches de collecte de pièces utilisent le champ e déjà utilisé par le moteur
(research/12-quests.md, confiance moyenne). Le cumul est une hypothèse à tester.

Le fichier facultatif tables/levels.json du cache contient un tableau
xp_min (XP cumulés depuis le niveau 1, premier seuil 0, ordre strictement
croissant), source et confidence (chaînes non vides). Format local uniquement.
Sans données valides, le niveau acquis est conservé et les XP s'accumulent.
