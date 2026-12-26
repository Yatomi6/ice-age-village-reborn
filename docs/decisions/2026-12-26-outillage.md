# Outillage Linux et isolation des agents

Décision retenue le 26 décembre 2026. Bash orchestre les outils déjà disponibles et Python utilise sa bibliothèque standard. La commande ./dev assigne un profil par tâche pour éviter les écritures concurrentes. Le cache utilisateur reste partagé en lecture seule. La coordination se fait par chemins et les fusions passent dans un répertoire temporaire testé avant validation. Cette méthode nécessite davantage d’espace disque et une recompilation pour chaque intégration.

Les livrables sont assemblés depuis une liste explicite de fichiers. Le test Android utilise une activité indépendante pour valider la compilation JNI avant tout choix de rendu. La validation graphique Linux utilise des données synthétiques temporaires.
