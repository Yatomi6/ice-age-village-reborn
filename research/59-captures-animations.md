# 59 — Captures d’animations et dialogues (R16)

Date de session : 2026-12-27 (CET). Les médias cités ci-dessous restent hors
du dépôt, dans `~/iav-validation/orig/r16-20261227/`. Aucun texte de dialogue,
image, son ou donnée de sauvegarde originale n’est reproduit dans ce document.

## Résultat de la session

L’application était bien lancée, mais son client Waydroid avait la classe
`waydroid.com.gameloft.android.ANMP.GloftIAHM`, le titre `Ice Age Village`,
une fenêtre de 1918 × 1052 sur le bureau 6. Le harnais R15 ne reconnaissait que
la classe littérale `Waydroid`; sa détection et son garde de focus ont été
ajustés pour accepter cette classe de jeu exacte, sans relâcher les vérifications
de fenêtre unique, visibilité, bureau, classe et PID.

La première scène observée était une introduction narrative, suivie du village
enneigé et d’une invite tutorielle initiale. Ce n’est pas le dialogue de quête
à compteur demandé. Après l’introduction, plusieurs événements ADB (tactile,
souris et validation clavier) n’ont pas ouvert les boutons visibles. L’arbre
d’accessibilité Android ne contient que la surface de jeu, sans contrôle
cliquable. L’application est restée sur l’invite tutorielle ; le niveau du
profil actif n’a donc pas pu être vérifié. Le multiplicateur XP ×100 est un
contexte fourni par le propriétaire, non vérifié dans cette scène.

Les vidéos disponibles sont muettes : l’enregistrement R15 assemble des
captures d’écran et les MP4 Android inspectés ne contiennent pas de flux audio.
Tous les sons sont donc **à confirmer** ; aucune absence de son en jeu n’est
conclue.

## Séquences réellement observées

| Séquence | PNG / vidéo locale | Déclencheur observé | Confiance et limites |
|---|---|---|---|
| Introduction narrative, plusieurs pages | `00-etat-initial.png`, `01-dialogue-quete-entree.png`, `02-dialogue-quete-apres-avance.png`, `03-dialogue-apres-avance.png`, `05-apres-dialogue-adb.png`, `06-dialogue-buck-avant-sortie.png`; vidéos `01-dialogue-quete-etapes.mp4` et `03-dialogue-vers-village.mp4` | Des pages successives sont visibles après des taps ADB dans la zone de continuation ; la dernière page précède l’entrée au village. La causalité exacte de chaque tap n’est pas isolée de l’avancement temporel de la scène. | Élevée pour les images et l’ordre des écrans ; moyenne pour le déclencheur. Ce contenu d’introduction ne montre ni compteur de quête ni popup de confirmation de monde. |
| Transition vers le village et première invite tutorielle | `07-apres-dialogue-buck.png`, `08-village-apres-dialogue.png`, `09-tutoriel-village-suite.png`, `10-tutoriel-stuff-ouvert.png`; vidéo `04-tutoriel-village.mp4` | Fin de la scène narrative, puis affichage du village et d’une invite guidant vers la navigation. Les taps ADB tentés sur les cibles suggérées n’ont pas avancé l’invite. | Élevée pour les états visibles et la séquence ; faible pour l’action censée valider l’invite, car elle n’a pas répondu aux interactions testées. |

Les captures `10b-tutoriel-apres-tap-stuff.png`,
`11-goals-ouvert.png`, `12-apres-invite-tuto.png`,
`13-apres-entree-tuto.png`, `14-tactile-explicite.png`,
`15-mouse-event-test.png` et `16-apres-bulle.png` conservent les essais
d’interaction ; elles n’établissent pas de transition de menu ou de quête.
Tous les chemins sont relatifs au dossier local indiqué en tête. Le dossier
partiel d’une tentative vidéo interrompue a été supprimé.

## Éléments non atteints et conditions de reprise

| Élément demandé | État R16 | Condition / provenance / confiance |
|---|---|---|
| Dialogue de quête à étapes et popup | Non atteint dans cette session. Les séquences ci-dessus sont l’introduction, pas une quête vérifiée. | La séquence statique de quête en deux étapes et sa confirmation figurent dans l’inventaire antérieur (`docs/design/inventaire-captures.md`, captures 22–25) ; cette source prouve les écrans fixes, pas leur animation ni leur déclencheur dynamique. Confiance élevée pour l’image antérieure, non vérifiée ici. |
| Tuto Kung Fu Scrat | Non atteint. | `research/28-mini-jeux-dino.md` §2 et §5.1 : seuil de déblocage niveau 3 dans `21_018` (confiance élevée) ; acheter/placer le bâtiment dédié puis le toucher et lancer le mini-jeu (déclenchement tiré du code et des clés de localisation, confiance moyenne à élevée). |
| Tuto Sid’s Egg Rescue | Non atteint. | `research/28-mini-jeux-dino.md` §3 et §5.1 : bâtiment bateau pirate au niveau 11 et mini-jeu au niveau 30 dans `21_018` (confiance élevée) ; toucher le bateau puis commencer le mini-jeu. Les écrans tutoriels sont référencés par les clés `.LANG`, mais leur affichage n’a pas été testé ici. |
| Dino World, Buck et glace | Non atteint. Ni l’entrée, ni les dialogues de Buck, ni l’animation de glace n’ont été rejoués. | `research/28-mini-jeux-dino.md` §4 et §5.1 : accès associé au niveau 25 et déblocage au niveau 35 dans `21_018` (confiance élevée). L’accès passe par l’entrée du monde ; le déclencheur exact de l’animation de glace reste inconnu dans les sources présentes. Le niveau du profil actif n’a pas été lu. |
| Bateau pirate | Non atteint. État, animation de placement et son non observés dans cette session. | Le bâtiment est associé au niveau 11 dans `21_018` (`research/28-mini-jeux-dino.md` §3 et §5.1, confiance élevée) ; l’accès au mini-jeu Sid’s Egg Rescue demande le niveau 30. L’animation de placement et son déclencheur exact restent à confirmer. |
| Nurserie : nid vide → œuf → bébé prêt | Non rejoué. | Les trois états fixes sont déjà visibles dans les captures 10–13 de `docs/design/inventaire-captures.md`. Pour produire une vidéo, repartir d’un nid vide, lancer l’action d’obtention d’un bébé, puis attendre l’incubation ou employer l’option de fin immédiate si disponible, et enfin récupérer le bébé prêt. Confiance élevée pour les états fixes antérieurs, non vérifiée pour la transition animée et sa durée dans cette session. |
| Menu mini-jeux | Non atteint. | L’inventaire antérieur contient un écran fixe de mini-jeu (capture 27). Kung Fu Scrat est accessible après son déblocage niveau 3 et via son bâtiment (`research/28-mini-jeux-dino.md` §2, §5.1 ; confiance élevée pour le niveau, moyenne pour le chemin d’interface). |

Les niveaux ci-dessus proviennent de la table originale décodée `21_018`,
documentée dans `research/28-mini-jeux-dino.md`; ils ne sont pas des mesures
faites pendant R16. Les déclencheurs d’interface et animations non observés
restent à valider en jeu.
