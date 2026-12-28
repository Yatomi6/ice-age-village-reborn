# Recette visuelle locale

Chaque remise UI commence par le menu touché. Rejouer le même parcours sur la base et sur la branche. Garder les images privées. La priorité va aux défauts qui empêchent de lire, cliquer ou fermer le panneau.

Depuis le dépôt, lancer `./dev visual options` pour observer puis `./dev visual options /chemin/prive/reference.png` pour contrôler. Autres parcours disponibles dans tools/infra/visual.sh (shop, collections, quests, nursery, achievements, guide, help, status, events, vip, unlocks).

Xvfb, xvfb-run, xauth, xdotool et ImageMagick 7 sont nécessaires. En leur absence arrêter le contrôle. Aucun lancement sur le bureau. Le client Linux utilise le cache local et une copie temporaire de ~/iav-save. Chaque exécution indique son dossier privé sous /tmp. Supprimer les images et journaux après revue.

Comparer à une référence approuvée du même état, langue, profil et format 1280×720. Vérifier le titre avant de lire le résultat. Le code 2 signale notamment une référence absente. Toute erreur ou différence bloque la validation. Le fichier pixels donne le nombre de pixels différents et diff.png les localise. Un résultat nul couvre uniquement cette image. Les animations et le fond peuvent varier. Consigner ces variations et garder le verdict ouvert. Ne jamais approuver automatiquement la sortie courante.

Dans la note du lot, fournir SHA, parcours, état, résolution, référence, écart avant/après, défauts résiduels et verdict. Inspecter le cadrage, les textes, superpositions, commandes et états pressés. Vérifier aussi ouverture, action, fermeture et retour avec un profil isolé sous Xvfb. Le script couvre seulement l’ouverture. Toute autre taille ou plateforme attend sa propre recette. Sans preuve, inscrire « à vérifier » dans le tableau. La CI publique utilise des données synthétiques.
