# Développer et tester sous Linux

## Deux tâches en parallèle

Utiliser Git, Bash, Python 3.10+ et Rust stable récent (1.89+ pour le verrouillage de fichiers). Sous Ubuntu, installer libasound2-dev, libx11-dev, libxi-dev et libgl1-mesa-dev. Le contrôle automatisé fonctionne sans écran ni ressources locales.

```bash
rustup component add clippy rustfmt
bash tools/check.sh
base=$(git rev-parse HEAD)
bash tools/agent.sh start interface "$base"
bash tools/agent.sh start stockage "$base"
bash tools/agent.sh list
```

Ouvrir chaque agent dans le chemin affiché. Dans son répertoire, lancer par exemple

```bash
bash tools/agent.sh env cargo run -p reborn-app -- "$HOME/iav-cache"
```

Chaque tâche a sa branche, son répertoire de compilation et un profil persistant sous `$XDG_STATE_HOME/reborn/agent/<tache>` (par défaut `~/.local/state/reborn/agent/<tache>`). Réutiliser un nom reprend son profil. Le préfixe env ne s’applique qu’à la commande lancée. Le cache reste partagé, à traiter en lecture seule. La protection des chemins entre agents relève du [protocole de coordination](../AGENTS.md). Les worktrees ne verrouillent pas les sources.

## Contrôles et livrables

`bash tools/check.sh` contrôle les chemins Git usuels des données privées, le format des modules techniques neufs, le build et les tests Rust verrouillés, Clippy et les tests Python. La liste de chemins ne détecte pas tout contenu propriétaire. Relire le diff avant commit. Les avertissements Clippy existants restent visibles et non bloquants.

GitHub Actions utilise le même script pour les push et pull requests. Un déclenchement manuel ou un tag v* produit aussi les livrables privés Linux et la sonde Android décrits dans le [guide de reprise](developpement.md). Après téléchargement, rétablir le droit d’exécution avec `chmod +x reborn-app`. Aucune publication automatique de release. Vérifier le quota Actions du dépôt privé avant utilisation.

## Diagnostiquer une session

- `REBORN_LOG=debug` règle le filtre. Valeurs off, error, warn, info (défaut), debug et trace. Sortie stderr horodatée en millisecondes Unix. `REBORN_LOG_FILE` ajoute un fichier dans un dossier existant avec rotation vers .1 à 2 Mo. Réserver ce chemin au client. Les journaux peuvent contenir des chemins locaux.
- F3 après l’accueil affiche les temps d’image sur 60 images, le nombre d’objets, la caméra et la sélection. `REBORN_DEBUG=1` l’active dès le départ. F4 affiche les rectangles et les ancrages des sprites en mode village.
- Les tests de mutation utilisent des entrées synthétiques reproductibles pour les manifestes de mods et les journaux de transaction. Chaque cible traite 4 096 cas par défaut. Pour augmenter la durée, lancer `REBORN_FUZZ_RUNS=100000 cargo test -p reborn-app fuzz_`. La campagne est déterministe, sans guidage par couverture.

### Mesurer une régression

```bash
cargo build --release --locked -p reborn-app
python3 tools/bench.py "$HOME/iav-cache" --mode 0 --frames 600
```

Utiliser le préfixe agent pour isoler le profil. Le client nécessite un affichage. Modes 0 atlas, 1 sprite, 2 village. Conserver les mêmes données, le mode, la résolution, la synchronisation verticale et les extensions entre essais. Vérifier que la scène attendue est chargée. Les FPS, moyenne et 95e percentile excluent 30 images de chauffe. Temps CPU cumulé, temps écoulé et pic mémoire en Kio incluent le chargement. Le processus se termine seul. Délai maximal de 300 secondes.

## Cache local

Créer une référence depuis un cache déjà vérifié, hors Git, sans import concurrent. Prévoir une copie complète sur disque.

```bash
python3 tools/cachectl.py snapshot ~/iav-cache ~/iav-reference-v1 --version v1
python3 tools/cachectl.py verify ~/iav-cache ~/iav-reference-v1 --version v1
python3 tools/cachectl.py restore ~/iav-repare ~/iav-reference-v1 --version v1
```

La comparaison signale ajouts, absences et différences de taille ou SHA-256. La version est choisie par l’opérateur. Une restauration vérifie les fichiers copiés avant de publier le répertoire neuf. Le cache actif reste intact. Relancer le client avec le nouveau chemin. Garder la référence privée.

## Sauvegardes

Utiliser un dossier dédié par profil sur un système Linux local avec verrouillage et liens physiques. Le client réserve le dossier parent de REBORN_SAVE pour la session. À chaque sauvegarde S, il synchronise les fichiers préparés puis publie .reborn-pending. Au démarrage, il valide les CRC et termine les renommages restants avant lecture. En cas de journal endommagé, il refuse l’ouverture. Conserver alors une copie du dossier complet avant intervention. Les lecteurs externes ignorant le verrou peuvent observer un état intermédiaire.

Le dossier .reborn-backup conserve la génération précédente des fichiers concernés. Pour revenir en arrière, fermer le client, travailler sur une copie du profil sans transaction en attente et lire journal.json. Pour chaque entrée d’indice i à partir de zéro, remplacer le fichier name de la copie par old-i si previous vaut true, sinon écarter ce fichier de la copie. Tester la copie avec REBORN_SAVE. Ne jamais modifier les fichiers de secours en place.

## Extensions visuelles v1

```bash
REBORN_MODS=docs/mod-example.json cargo run -p reborn-app
```

Après l’accueil, F5 recharge les fichiers. Séparer les chemins par deux-points sous Linux. Maximum 16 manifestes de 16 Kio chacun. Un manifeste contient schema égal à 1, id unique (1 à 48 caractères alphanumériques ASCII, tiret ou souligné) et enabled booléen. Champs facultatifs background, ground et selection en RGB de 0 à 255, banner sur 64 octets UTF-8 maximum. Les bannières s’ajoutent et la dernière couleur définie prévaut. Les manifestes invalides sont ignorés avec avertissement. Aucun script ni changement de progression.
