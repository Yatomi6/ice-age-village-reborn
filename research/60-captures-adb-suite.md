# 60 — Captures appariées par ADB (R19)

Session : 2026-12-27 (CET). Les captures originales restent hors dépôt sous
`~/iav-validation/references/`. Aucun asset, texte original, APK ou état de
sauvegarde n'est ajouté au dépôt.

## Résultat

Aucune nouvelle capture ni interaction de jeu n'a été réalisée pendant R19 :
`adb devices -l` voit `192.168.240.112:5555` en état `device`, mais les commandes
`adb shell wm size` et `adb shell id` n'ont pas répondu dans les délais impartis
(codes de sortie 124). Une tentative de reconnexion ADB a également bloqué et a
été interrompue. Aucun événement tactile ADB n'a été envoyé, aucune taille
d'écran n'a été changée et la fenêtre Waydroid n'a pas été focalisée.

La paire C8 déjà présente dans le dossier de sortie a été vérifiée, sans être
modifiée :

| Scène documentée | Fichier local | Dimensions | SHA-256 |
|---|---|---:|---|
| Village, étape tutorielle après l'achat/placement du premier paresseux | `original-village-tutoriel-1280x720.png` | 1280×720 | `071e6e4eeaf51e8e5bd0d9508b3b667f8a1f9b64c51c5924dbcf990e21564f0e` |
| Même état narratif, seconde résolution | `original-village-tutoriel-938x522.png` | 938×522 | `4cc74cbd51b2bccd726739e131c375628111374fcd18fc7cdff4f260e7c60a25` |

Ces deux images ont été produites par C8, pas par R19. C8 rapporte qu'aucune
entrée de jeu n'a été envoyée entre elles et que la taille Android a ensuite
été réinitialisée. Elles montrent une invite du tutoriel guidant vers l'étape
suivante. La séquence antérieure documentée par C8 indique qu'un
`adb shell input motionevent DOWN/UP` sur le contrôle de validation du
placement a fait avancer le tutoriel ; confiance élevée pour la transition
observée, moyenne pour l'attribution causale de chaque geste. La paire ne
prouve pas l'égalité pixel à pixel, les animations continuant entre les
captures.

## Profil, provenance et confiance

- **Dernier profil observé** : niveau 1, selon le diagnostic C8. Ce n'est pas
  le profil Yatomi niveau 36. Le shell Android étant bloqué pendant R19, le
  profil courant n'a pas pu être relu ; aucune progression n'a été demandée
  pendant cette session.
- **Paire disponible** : seule la scène tutorielle ci-dessus est appariée aux
  deux résolutions requises. Les références R14 à 1168×730 et les états R16
  cités ci-dessous sont des preuves antérieures, pas de nouvelles paires R19.
- **Confiance** : élevée pour les dimensions et empreintes des PNG existants,
  vérifiées localement ; élevée pour le contenu visible et la séquence décrite
  dans les notes C8/R16/R14 ; faible pour l'accessibilité actuelle des écrans
  non revisités, faute de commandes `adb shell` fonctionnelles.
- **Niveaux** : Kung Fu Scrat se débloque au niveau 3, Sid's Egg Rescue au
  niveau 30, l'accès à Dino World au niveau 25 et son déblocage au niveau 35.
  Provenance : table originale `21_018`, `research/28-mini-jeux-dino.md`
  §1/§5.1 ; confiance élevée. Ces seuils ne sont pas des observations du
  profil de cette session.

## Couverture demandée

| Écran | État de la paire 1280×720 / 938×522 | Provenance et limite |
|---|---|---|
| Étapes du tutoriel | Une étape, paire C8 existante ; aucune nouvelle étape atteinte | C8 : session continue au niveau 1 observé. R16 a documenté séparément l'introduction et une invite tutorielle, sans paire aux deux tailles demandées. |
| Panneau GOALS | Non apparié, non ouvert pendant R19 | R14 capture le tiroir latéral, pas une ouverture GOALS vérifiée ; R16 rapporte que l'invite tutorielle empêchait d'ouvrir le panneau. Accessibilité actuelle inconnue. |
| Popup de quête | Non apparié | R14 décrit des images fixes de quêtes ; R16 n'a pas atteint une popup de quête à compteur. Pas de déclencheur R19 vérifié. |
| Dialogue à étapes | Non apparié | R14 référence des états fixes à étapes. R16 a observé une introduction narrative à plusieurs pages, qui ne démontre pas le dialogue de quête demandé. |
| Confirmation | Non appariée | R14 référence une confirmation fixe ; aucun déclencheur ni état correspondant n'a été observé pendant R19. |
| Nurserie : nid vide, incubation, bébé prêt | Aucun état apparié | R14 décrit des captures fixes préexistantes des trois états ; ni leur présence ni leur déclencheur n'ont été vérifiés sur le profil actif. |
| Menu des mini-jeux | Non apparié | R14 référence un menu Kung Fu Scrat ; le niveau 1 rapporté par C8 est inférieur au seuil 3 de `21_018`. Aucun accès vérifié pendant R19. |
| Résultat de mini-jeu | Non atteint, aucun PNG | Aucune capture de résultat dans R14/R16 ; Kung Fu Scrat requiert le niveau 3. Le contenu chiffré des récompenses n'est pas déduit de ces sources. |

Cette matrice ne transforme pas les captures fixes de R14, les séquences R16
ou les niveaux extraits de `21_018` en observations de cette partie. Les scènes
non atteintes restent à confirmer dans une session où ADB répond, en gardant
le profil et l'étape de tutoriel explicitement identifiés.

## Méthode ADB et limites

La méthode C8 reste la référence pour reprendre les captures : vérifier
l'appareil, l'état de l'écran et le profil par ADB sans focaliser la fenêtre ;
avancer uniquement vers la cible tutorielle avec `adb shell input motionevent
DOWN/UP` (un `input tap` peut échouer) ; stabiliser la scène ; prendre les deux
captures sans nouvelle entrée de jeu, une à `1280x720`, l'autre à `938x522` ;
vérifier les PNG et exécuter `adb shell wm size reset` après la paire. Conserver
les fichiers et diagnostics uniquement sous `~/iav-validation/references/`.

R19 n'a pas pu appliquer ce protocole : même les requêtes de lecture ADB
expirent. Aucun `wm size reset` supplémentaire n'a donc été nécessaire, car
aucune commande de changement de taille n'a réussi. Ne pas contourner le blocage
avec root, modification d'APK, entrée hôte/uinput ou focalisation Waydroid.

## Éléments à reprendre

1. Rétablir une réponse du shell ADB, puis relire `wm size`, l'activité et le
   profil sans toucher à l'état de jeu.
2. Continuer le tutoriel avec les gestes ADB `motionevent` seulement, et noter
   chaque étape et son déclencheur avant de capturer une paire.
3. N'ajouter que les paires des panneaux réellement atteints ; pour chaque
   scène, noter le profil, le niveau, l'état, la séquence d'entrée et le niveau
   de confiance. Restaurer `wm size` après chaque paire.
4. Confirmer séparément les dialogues/GOALS, la nurserie et les mini-jeux ; ne
   pas déclarer accessibles sur la seule base des captures d'inventaire R14.
