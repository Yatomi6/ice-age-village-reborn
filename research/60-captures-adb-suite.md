# 60 — Captures appariées par ADB (R19)

Session : 2026-12-27 (CET). Les références originales restent hors dépôt sous
`~/iav-validation/references/`. Aucun asset, texte original, APK ou état de
sauvegarde n'est ajouté au dépôt.

## Résultat de cette reprise

La première commande imposée était `timeout 8 adb devices` : elle a répondu
avec `192.168.240.112:5555 device`. La commande suivante,
`timeout 8 adb shell echo ok`, a expiré (code 124). Conformément à la consigne,
aucune reconnexion ni autre commande ADB n'a été tentée après cet échec. Aucun
geste n'a été envoyé, aucune capture nouvelle n'a été prise et aucun
changement de résolution n'a été demandé. `wm size reset` n'a donc pas été
exécuté par R19.

L'orchestrateur avait indiqué avant la session que Waydroid et son conteneur
étaient RUNNING, que `wm size` affichait 476×259 et que le lanceur Android
était au premier plan. Ces éléments sont un état communiqué, non des mesures
relues par R19 : le shell ADB n'a pas répondu. La fenêtre Waydroid n'a pas été
focalisée et aucune entrée hôte/uinput, root ou modification d'APK n'a été
utilisée.

## Paire C8 conservée comme référence antérieure

Les deux PNG C8 hors dépôt ont été vérifiés localement pendant cette reprise.
Ils sont intacts et conservent les dimensions et empreintes ci-dessous ; ils
ne sont pas des sorties R19.

| Scène documentée | Fichier local | Dimensions | SHA-256 |
|---|---|---:|---|
| Village, étape tutorielle après l'achat/placement du premier paresseux | `original-village-tutoriel-1280x720.png` | 1280×720 | `071e6e4eeaf51e8e5bd0d9508b3b667f8a1f9b64c51c5924dbcf990e21564f0e` |
| Même état narratif, seconde résolution | `original-village-tutoriel-938x522.png` | 938×522 | `4cc74cbd51b2bccd726739e131c375628111374fcd18fc7cdff4f260e7c60a25` |

C8 rapporte qu'aucune entrée de jeu n'a été envoyée entre ces deux captures et
que la taille Android a ensuite été réinitialisée. Elles montrent une invite
du tutoriel vers l'étape suivante ; l'animation a continué, donc l'état n'est
pas pixel-identique. Le geste `adb shell input motionevent DOWN/UP` sur le
contrôle de validation du placement a fait disparaître le mode placement et
avancer le tutoriel (confiance élevée pour la transition observée, moyenne
pour la causalité du geste). `input tap` n'était pas reproductible et un autre
DOWN/UP n'a pas ouvert le panneau du menu pendant le tutoriel. Ces faits sont
la méthode C8 de reprise, pas des interactions R19.

## Profil, niveaux et provenance

- Dernier profil observé : niveau 1 d'après C8, pas le profil Yatomi niveau
  36. Le profil courant n'a pas pu être relu lors de R19.
- Les seuils disponibles proviennent de la table originale `21_018`, décrite
  dans `research/28-mini-jeux-dino.md` §1/§5.1 : Kung Fu Scrat niveau 3,
  Sid's Egg Rescue niveau 30, accès Dino World niveau 25 et déblocage Dino
  World niveau 35. Confiance élevée pour ces valeurs extraites ; elles ne
  décrivent pas le niveau de profil observé pendant cette session.
- R14 décrit les états fixes de quête, confirmation, nurserie et menu de
  mini-jeu ; R16 rapporte une introduction narrative et une invite tutorielle.
  Ce sont des références antérieures à une seule résolution ou des séquences
  non appariées, pas des captures R19 ni une preuve d'accessibilité sur le
  profil actif.

## Couverture R19

| Écran demandé | Résultat R19 en 1280×720 + 938×522 | Limite / provenance |
|---|---|---|
| Étapes du tutoriel | Aucune nouvelle paire ; seule l'étape C8 ci-dessus est conservée | Pas de shell pour envoyer le geste ADB ou observer la suite. |
| GOALS | Non atteint, non apparié | R14 décrit le tiroir, mais R19 n'a pas pu l'ouvrir. |
| Popup de quête | Non atteint, non apparié | Aucune séquence ni déclencheur observé par R19. |
| Dialogue à étapes | Non atteint, non apparié | Les pages d'introduction de R16 ne prouvent pas le dialogue de quête. |
| Confirmation | Non atteinte, non appariée | R14 référence une image fixe, sans déclencheur R19. |
| Nurserie : nid vide / incubation / bébé prêt | Aucun état observé ou apparié | R14 décrit les images fixes ; ni présence ni transition vérifiée sur ce profil. |
| Menu des mini-jeux | Non atteint, non apparié | Kung Fu Scrat demande le niveau 3 selon `21_018` ; C8 avait observé le niveau 1. |
| Résultat de mini-jeu | Non atteint, aucune capture | Aucun mini-jeu lancé ; seuils et état courant non vérifiés. |

Confiance élevée pour le résultat de la commande ADB, l'absence de geste R19,
et les caractéristiques locales des PNG C8 vérifiées. Confiance faible pour
l'accessibilité actuelle de tout écran non revisité ; ne pas présenter les
références R14/R16 comme des observations de cette partie.

## Méthode et reprise

La séquence de reprise prévue reste : vérifier l'appareil et le shell sans
focaliser Waydroid, relire résolution/activité/profil, puis avancer avec
`motionevent DOWN/UP` uniquement vers la cible tutorielle. Pour chaque écran
réellement atteint, stabiliser l'état, capturer aux deux tailles 1280×720 et
938×522 sans nouvelle entrée de jeu entre les captures, vérifier localement
les dimensions et exécuter `adb shell wm size reset`. Conserver PNG et
diagnostics uniquement sous `~/iav-validation/references/`.

Cette reprise s'arrête au timeout de `adb shell echo ok` : ne pas multiplier
les tentatives de reconnexion. Lorsque le shell répondra, vérifier d'abord si
la taille 476×259 communiquée par l'orchestrateur est toujours active et la
restaurer selon le protocole avant les captures. R19 ne peut pas confirmer si
cette taille est un override ni réinitialiser la résolution sans shell ADB.
