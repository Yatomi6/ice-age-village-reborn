# 47 — Robustesse des sauvegardes (S3)

Le code traite séparément les blocs IceAge* désignés dans le projet par
`iav_save.bin`. Aucun conteneur monolithique supplémentaire n'est établi.
Sources et confiance des offsets dans [S1](27-saves-fields.md) et
[le format initial](11-save-format.md). Les règles de rejet ci-dessous sont
des choix de compatibilité Reborn, sans prétention de reproduire les erreurs
du client d'origine.

## Contrat de lecture et de réécriture

- Map exige 104 octets, des noms UTF-8 de 1 à 64 octets et exactement sept
  zéros finaux comme l'écrivain existant. Une autre terminaison est rejetée.
  Les deux captures ne distinguent pas alignement et terminaison. Les octets
  d'en-tête et les 18 octets d'état restent opaques à la réécriture.
- QuestStatuses exige la version 2.2.0, le nombre exact d'entrées et leurs
  35 octets complets. Une version antérieure ou future est refusée car aucune
  taille par entrée ne permet de sauter de nouveaux champs. Les identifiants
  inconnus et octets réservés sont conservés. Les écritures contrôlées
  refusent les longueurs non représentables et les vues divergentes du brut.
- PlayerVO conserve la vue minimale historique dès 48 octets, avec nom vide
  si absent ou illisible. La vue détaillée exige le gabarit S1. Le patch
  préserve les extensions et ne synchronise pas la paire à 649.
- Collections admet une version différente si le préfixe reste lisible.
  Conserver la queue brute pour une réécriture exacte. Seule la version
  1.1.7 interprète deux indicateurs complets. La session refuse les versions
  et extensions qu'elle ne sait pas restituer. NewAchievements exige des
  booléens 0/1. Inventory lit le compteur historique ou une version négative
  représentable en u16, avec métadonnées dès la v2. La compatibilité des
  versions futures suppose la stabilité de ce préfixe.
- Breeding conserve la fin après trois emplacements. DTData exige 56 octets.
  Les contrôles structurels ne détectent pas une modification plausible
  d'une valeur ni une corruption dans les plages opaques.

## Interprétations à confirmer

Confiance moyenne pour les temps en ms de Map (état +7), PlayerVO (375 et
durée à 1085), DTData et pour le rôle des indicateurs et du temps de quête
(+12, +27). Les événements associés restent incertains. Les libellés niveau,
XP et glands sont historiques, surtout XP à 12. Seules des captures avant
et après une action isolée permettraient de les valider.
