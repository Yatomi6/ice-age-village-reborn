# 58 — Références originales appariées (C8)

Date : 2026-12-27 (CET). Les captures restent hors dépôt dans
`~/iav-validation/references/`. Aucun média, texte de jeu, asset ou fichier de
sauvegarde original n’est inclus dans cette note.

## Résultat et état de confiance

Une paire de captures du village en tutoriel a été produite :

| Résolution Android | Capture locale |
|---|---|
| 1280×720 | `original-village-tutoriel-1280x720.png` |
| 938×522 | `original-village-tutoriel-938x522.png` |

Les deux fichiers ont les dimensions PNG demandées. Ils montrent le même profil
et la même étape narrative après l’achat/placement du premier paresseux ; aucune
entrée de jeu n’a été envoyée entre les deux captures. La scène et ses
animations ont continué, donc les images ne sont pas pixel-identiques. Aucun
hash de sauvegarde n’a été obtenu : l’égalité d’état est établie par la session
continue sans action de jeu entre les captures, pas par une comparaison
octet-à-octet.

**Limite importante :** l’état visible est un tutoriel de niveau 1, et non le
profil Yatomi niveau 36 demandé. Le profil actif ne correspond donc pas à la
référence attendue pour PC-01. La paire est une preuve de protocole et une
référence partielle ; elle ne constitue ni un village stabilisé ni une base
appariée de toutes les scènes. Les captures contiennent une bande noire en bas
aux deux résolutions ; l’origine exacte (barre système ou letterboxing) reste à
confirmer. Elles ne sont pas rognées.

## Accès et diagnostic d’interaction

- `adb devices -l` a vu `192.168.240.112:5555` en état `device`.
- `adb shell wm size` avant l’essai : `Physical size: 1918x1052`; la capture
  Android correspondante avait aussi 1918×1052 pixels. `adb shell wm density`
  a retourné 180.
- La fenêtre Waydroid est la classe de jeu
  `waydroid.com.gameloft.android.ANMP.GloftIAHM`, PID 21377, géométrie
  Hyprland `[1,27]`, `1918×1052`, bureau 6. Android indiquait
  `MainActivity` comme fenêtre/activité focalisée. Le bureau Hyprland actif
  était le bureau 2 ; l’application n’était donc pas au premier plan côté
  bureau. L’identité shell ADB était `uid=2000(shell)`, sans root.
- Les premiers `adb shell input tap` n’ont pas avancé de façon reproductible
  les boutons guidés du tutoriel. Un tap sur une autre zone a ouvert la
  boutique, mais l’étape tutorielle pouvait également avoir progressé ; la
  causalité de ce tap seul est incertaine. Un `input swipe` et un
  `input mouse tap` n’ont pas confirmé le bouton visé. Les coordonnées de
  capture et `wm size` étaient néanmoins cohérentes ; les écarts ne s’expliquent
  pas par une résolution Android différente de celle de la capture. Un
  remappage interne de la surface de jeu n’a pas été isolé.
- Avant la consigne explicite de ne pas mettre la fenêtre au premier plan, le
  harnais gardé `tools/orig_capture.py` a temporairement focalisé Waydroid pour
  vérifier les coordonnées uinput. Ces clics ont ouvert le détail de l’animal
  puis amorcé son achat et son placement. La fenêtre a été défocalisée au
  retour sur le bureau 2. Après cette consigne, aucune action hôte/uinput ni
  focalisation de Waydroid n’a été utilisée.
- Une paire explicite `adb shell input motionevent DOWN/UP` sur le contrôle de
  validation du placement a fait disparaître le mode placement et progresser
  vers la scène tutorielle suivante. C’est la méthode ADB qui a débloqué cette
  étape ; un autre DOWN/UP sur le bouton de menu inférieur droit n’a pas ouvert
  le panneau, le tutoriel restant actif. Continuer les essais ADB à partir de
  la cible pointée par le tutoriel, sans ramener la fenêtre hôte au premier
  plan.

Les essais et captures de diagnostic sont locaux uniquement. Aucun root,
modification d’APK ou changement de code du jeu n’a été effectué. La progression
du tutoriel a modifié l’état du jeu, conformément à l’autorisation de la tâche ;
ne pas interpréter le solde affiché comme une preuve indépendante du coût ou de
la transaction.

## Protocole reproductible de capture appariée

1. Vérifier la cible sans la focaliser : `adb devices -l`,
   `adb shell wm size`, `adb shell wm density`,
   `adb shell dumpsys window` (activité actuelle), et une capture témoin par
   `adb shell screencap -p`. Vérifier que la capture témoin et les coordonnées
   correspondent à la taille Android.
2. Stabiliser la scène, noter l’écran et l’étape de tutoriel, puis ne plus
   envoyer d’entrée de jeu jusqu’à la fin de la paire. Ne pas capturer deux
   profils ou deux étapes de progression différentes sous un même nom d’écran.
3. Pour chaque résolution, employer ADB, attendre la stabilisation, capturer,
   rapatrier le PNG hors dépôt, puis vérifier ses dimensions avec `file` :

   ```sh
   adb -s 192.168.240.112:5555 shell wm size 1280x720
   sleep 2
   adb -s 192.168.240.112:5555 shell screencap -p /sdcard/c8-1280.png
   adb -s 192.168.240.112:5555 pull /sdcard/c8-1280.png \
     "$HOME/iav-validation/references/<scene>-1280x720.png"
   adb -s 192.168.240.112:5555 shell rm /sdcard/c8-1280.png

   adb -s 192.168.240.112:5555 shell wm size 938x522
   sleep 2
   adb -s 192.168.240.112:5555 shell screencap -p /sdcard/c8-938.png
   adb -s 192.168.240.112:5555 pull /sdcard/c8-938.png \
     "$HOME/iav-validation/references/<scene>-938x522.png"
   adb -s 192.168.240.112:5555 shell rm /sdcard/c8-938.png
   adb -s 192.168.240.112:5555 shell wm size reset
   ```

   Toujours restaurer `wm size reset`, y compris après une erreur. Les deux
   captures de cette paire ont été prises dans cet ordre, sans entrée de jeu
   entre elles ; seule la résolution a changé.
4. Conserver les PNG, les manifestes et tout état de sauvegarde uniquement
   sous `~/iav-validation/references/`. Ne pas tenter de lire les données
   privées de l’application avec root. Si une égalité cryptographique de
   sauvegarde est requise, utiliser un export non-root fourni/accessible
   séparément, hors dépôt ; sinon qualifier explicitement l’égalité de
   transactionnelle, comme ici.
5. Capturer chaque autre écran comme une paire distincte, en enregistrant le
   nom de scène et l’état de profil, et sans action gameplay entre ses deux
   résolutions. Les captures actuelles ne couvrent pas cette matrice.

## Limites et reprise

- La résolution Android initiale (1918×1052) n’est ni 1280×720 ni 938×522 ;
  les tailles demandées ont été appliquées temporairement par `wm size`, puis
  réinitialisées.
- Le niveau 1 et le tutoriel actif ne correspondent pas au profil annoncé de
  niveau 36. Ne pas élargir la paire actuelle à d’autres scènes comme si l’état
  était conforme ; retrouver d’abord le profil voulu ou obtenir confirmation de
  l’état de sauvegarde attendu.
- Seule la paire de scène tutorielle du village a été produite. Boutique,
  quêtes, nurserie, collections, succès, déblocages, menus, VIP, événements et
  mini-jeux restent sans références appariées dans cette passe.
- Le contrôle tactile ADB n’est pas uniformément fiable avec `input tap`.
  `motionevent DOWN/UP` a fonctionné pour valider le placement, mais n’a pas
  ouvert le menu inférieur droit pendant le tutoriel. Si l’étape demandée
  n’est pas la cible pointée, consigner le blocage plutôt que de réactiver le
  focus hôte.
