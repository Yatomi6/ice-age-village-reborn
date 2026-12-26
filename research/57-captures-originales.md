# 57 — Harnais de captures du jeu original (Waydroid)

Le script `tools/orig_capture.py` capture et pilote la fenêtre Waydroid avec
Hyprland, `grim`, `ffmpeg` et `python3-evdev`. Il n'accède pas aux fichiers
privés de l'application et ne dépend ni d'ADB ni de root.

## Utilisation

```bash
python3 tools/orig_capture.py info
python3 tools/orig_capture.py shot /tmp/iav-original-village.png
python3 tools/orig_capture.py record ~/iav-validation/orig/village.mp4 \
  --duration 5 --fps 10
python3 tools/orig_capture.py move 900 500
python3 tools/orig_capture.py click 900 500
python3 tools/orig_capture.py key Escape
python3 tools/orig_capture.py --dry-run click 900 500
```

Les sorties image/vidéo doivent être hors du dépôt Git. `record` accepte un
fichier `.mp4` ou `.gif`, conserve les images PNG dans un dossier voisin
`<nom>-frames/`, puis assemble le flux avec `ffmpeg`. Les coordonnées de
souris sont absolues sur l'écran (0..1919 × 0..1079 pour l'affichage courant)
et doivent être dans la fenêtre Waydroid.

## Gardes et restauration

`info` affiche la fenêtre, sa géométrie et son bureau, le bureau/focus actifs,
la position du curseur et les dimensions des écrans. `shot`, `record` et les
actions d'entrée retrouvent une unique fenêtre `class:Waydroid`, vérifient
qu'elle est mappée, basculent vers son bureau avec
`hyprctl dispatch 'hl.dsp.focus({ workspace = "3" })'`, puis contrôlent le
bureau et le PID/classe de la fenêtre active avant et après capture/action.
Le bureau de départ est toujours restauré, y compris en cas d'erreur. Les
actions souris vérifient le curseur via `hyprctl cursorpos` et le replacent à
sa position de départ avant de revenir au bureau initial. La capture utilise
un fichier temporaire et le renomme seulement après vérification post-capture.

`--dry-run` affiche les commandes prévues sans changer de bureau, envoyer
d'entrée, ni créer de sortie. Exemple équivalent :

```bash
python3 tools/orig_capture.py shot /tmp/iav-original.png --dry-run
```

## Contexte de validation et limites

La session autorisée en date du 26 décembre 2026 utilise l'APK moddé (XP ×100 ;
dépenser une ressource la fait gagner), sur un profil « Yatomi » niveau 36,
avec Dino World et le bateau pirate débloqués. L'environnement Waydroid est
rooté et GameGuardian est disponible pour l'état Android si nécessaire ; ce
script ne lit pas les fichiers de l'application (uid hôte 10148, mode 700).
Les captures, vidéos, sons, textes et sauvegardes restent dans `/tmp` ou
`~/iav-validation/orig/`, jamais dans le dépôt.

Le garde exige que Waydroid soit la fenêtre active : si un changement de
bureau partagé ou une autre fenêtre interrompt l'action, elle échoue plutôt
que de capturer ou cliquer ailleurs. La définition uinput de la souris reprend
la plage ABS_X/ABS_Y 0..1919/0..1079 documentée en V11 ; les écrans à
dimensions différentes ne sont pas automatiquement remappés. Les touches
doivent correspondre à des codes `KEY_*` connus d'evdev.
