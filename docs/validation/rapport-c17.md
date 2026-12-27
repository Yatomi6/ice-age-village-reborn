# C17 — Comparaison visuelle

Les numéros suivent [R12](../design/inventaire-captures.md). Les PNG de référence sont dans
`~/code/perso/ice-age-village-reborn/screenshots/`. Les preuves restent dans
`~/iav-validation/ui-captures/`. Pour chaque nom de vue, consulter
`avant/<vue>-938.png`, `apres/<vue>-938.png` et leurs variantes `-1280.png`.
`mesures.txt` donne pour chaque original les six couleurs dominantes et les
composantes connexes par teinte (x, y, largeur, hauteur). Mesure RGB sur 1168 × 730,
tolérance par canal <12, <55 pour le rouge, seuil de 150 pixels. Forte confiance
sur les aplats, moyenne sur les boîtes qui excluent ombres et dégradés.
Convertir en % par division par 11,68 et 7,30. Exemple sur la boutique,
317,100,760,561 donne 27,1 %, 13,7 %, 65,1 %, 76,8 %. Le disque rouge
1054,32,58,57 est intérieur à la cible blanche. Le client conserve son canevas 938 × 522.
P0 indique un élément absent, masqué ou illisible, P1 un écart de présentation, P2 une finition.

| # | Vue et accès | Avant | Après et limites |
|---|---|---|---|
|1|village, Entrée puis →|P1 barre massive et textes décalés en 1280|Montants, VIP, badge et boutons réalignés. P1 avatar schématique, scène et zoom différents.|
|2|clic sur un bâtiment|P0 pas de fiche avec déplacement et rangement|Sélection monde seule. Pas de panneau équivalent à l’en-tête bleu 390,364,361,76 ni de capture dédiée.|
|3|village, objectifs|P1 tiroir gauche absent|Rail droit conservé pour les actions disponibles. Pas de variante à gauche.|
|4|g, G puis Entrée|P0 fenêtre bleue avec portrait absente|Le parcours existant ouvre l’objectif vert #23. La liste GOALS reste verte selon R14. Pas de variante bleue 358,149,738,283.|
|5|village, menu|P1 barre permanente|Cibles du HUD agrandies, rail permanent. Pas de vue sans commandes latérales.|
|6|p, P puis → ×2|P0 titre sous le HUD|Titre et soldes séparés, onglet orange visible dans extra/cat2. Catégorie vide sur ce profil.|
|7|p, P|P0 images absentes|Sprites visibles, sauf première fiche sans rendu. P1 grille 3×2 conservée au lieu de deux lignes. Voir aussi detail par I.|
|8|P, amis|P0 pas de catégorie équivalente|Pas de vue amis. Seul le gabarit commun de grille est contrôlé avec p.|
|9|P puis → ×3|P0 illustrations absentes|extra/cat3 montre les six aperçus et les niveaux requis. P1 sprites du village avec socle, sans recadrage propre à chaque espèce.|
|10|n, N|P0 boutons par-dessus le pied|Deux compteurs visibles, nid libre, deux cadenas et soldes. P1 nids dessinés, personnage absent et total terminé inconnu.|
|11|N, deux libres|P1 dépend de la sauvegarde|Non atteint. extra/nid montre la fiche du premier nid par clic.|
|12|N, œuf|P1 compteur et accélération à contrôler|Aucun œuf dans le profil. Test du format de durée seulement, unité du champ non confirmée.|
|13|N, départ|P1 état dépend du profil|Non atteint. Libellés et états couverts par tests, aucune validation visuelle du délai.|
|14|chargement, démarrage|P0 illustration des œufs absente|Barre animée de transition visible. P1 fond forestier du cache au lieu des œufs.|
|15|inv, O puis Tab|P0 Tab ouvre les atlas|Tab et clic ouvrent l’onglet. Avant par clic dans avant/extra/inv. Stock vide, quantité, illustration et placement non observés.|
|16|o, O|P0 montants blancs sur blanc|Chiffres bleu foncé, images, verrous et onglets visibles. P1 liste de navigation conservée. Coche non atteinte.|
|17|v, V|P0 panneau bleu|Violet #771F77, or et bandeau orange, X cliquable. P1 liste de bonus sans médaillon ni illustration. Retour vérifié dans extra/fermeture.|
|18|pièces, + du HUD|P0 catalogue absent|Le lien ouvre la boutique générique. Aucun écran d’achat réel ajouté.|
|19|glands, + du HUD|P0 catalogue absent|Même limite que #18. Le compteur reflète le solde de la session.|
|20|chargement, démarrage|P1 conseil vert absent|Bandeau vert et conseil localisé visibles, fond différent. Avant limité à titre, transition trop brève pour la première série.|
|21|village, autre monde|P1 variante de terrain absente|Seul le HUD sur neige est vérifié. Pas de bascule de monde.|
|22|G, acceptation|P1 personnage dessiné devant le cadre|Ordre corrigé dans le code. Quête déjà active, introduction non atteinte. Le tutoriel C15 est distinct.|
|23|G puis Entrée|P1 bandeau à contrôler|extra/objectif montre progression, texte et action orange. P0 action de saut absente sur ce profil, P1 portrait et icône schématiques.|
|24|confirmation de destination|P1 accès conditionnel|Non atteinte. extra/confirmation montre uniquement la confirmation d’achat par P puis Entrée, annulée avec Échap.|
|25|chargement, démarrage|P1 variante glacier absente|Même transition que #20. Pas de sélection de fond et de couleur selon le monde.|
|26|clic bâtiment de jeu|P0 popup absente|Pas de fenêtre contextuelle équivalente. M ouvre directement le menu.|
|27|m, M|P0 texte multiligne débordant|Libellés contenus, boutons côte à côte. P1 menu double et pictogrammes simplifiés. Deux jeux verrouillés, coût non décodé, partie, pause et résultat non vus.|
|28|carte|P0 écran absent|Aucune scène carte jouable identifiée dans les routes du client. Pas de capture équivalente.|

## Conditions et portée des preuves

Deux sessions Xvfb privées, rendu Linux, langue française, profil initial de niveau 1,
cache local en lecture seule. La référence est en anglais et plus avancée.
Chaque paire porte les suffixes `-938.png` (938 × 522) et `-1280.png` (1280 × 720).
Les 42 PNG avant et 72 PNG après incluent des répétitions de démarrage et non autant de vues distinctes. La série initiale précède C15. Dans la série finale, la flèche droite ferme le
tutoriel et réinitialise aussi le zoom. Les différences de caméra ne servent donc
pas à juger les proportions de l’interface. Le titre du tutoriel dépasse son
cadre à 938 × 522, voir `apres/tutoriel-938.png`. Module réservé à C15.

Les vues secondaires sont `F1` (guide), `F7` (options), `b` (statut), `k` (succès),
`l` (déblocages), `e` (événements) et `v` (VIP). Le cadre et sa fermeture sont
visibles. Aucun événement actif dans le profil. `h` montre le village après
retour des options, et le menu ouvert directement par Échap est visible dans `apres/menu/pause`. Les popups de fin de
collection et les changements de langue n’ont pas été exercés.

## Mesures et décisions

Les aplats dominants et les boîtes de chaque capture se trouvent dans
`mesures.txt` hors Git. Les fiches claires sont proches de #F1F1F1, les liserés
blancs de #FFFFFF. Les titres blancs utilisent la police du cache. Les tons
foncés sur fiche visent la lisibilité. La mesure du contour des glyphes est moins
fiable à cause du lissage. Rayons, ombres et effets d’appui sont des choix du
client. Les transitions ne sont pas déductibles des PNG (P2).

| Références | Aplat principal en pixels | Conséquence pour le client |
|---|---|---|
|6–9|orange 317,100,760,561|Onglets à gauche, environ 65 % de largeur pour le catalogue.|
|10–13|bleu 333,95,737,508|Soldes au-dessus de l’en-tête et pied séparé.|
|15–16|orange 85,143,984,536 puis 83,143,986,370|Réserver le bas aux récompenses dans collections.|
|17|violet 113,485,934,150|Couleur reprise pour le corps du panneau des avantages.|
|18–19|orange 78,106,988,582|Référence seulement.|
|20 et 25|vert 157,575,854,91 et bleu 157,576,854,90|Bandeau de conseil autour de 73 % de largeur.|
|22–24|vert 373,163,718,435 puis 356,152,737,280 et 279,163,621,235|Conserver trois gabarits de dialogue et une cible de fermeture de 44 unités.|
|27|bleu 336,153,706,538, rouge 1023,93,57,57|Croix en débord, actions en bas des cartes.|

Les preuves de rendu portent sur les états indiqués dans le tableau. La
couverture des 28 références ne vaut pas validation visuelle des 28 états.
Les images restent hors Git. Aucun texte propriétaire ou chiffre de gameplay
n’est extrait pour être intégré au code.
