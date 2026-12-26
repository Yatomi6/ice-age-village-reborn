# Import local depuis un APK

Depuis la racine du projet, avec votre propre APK complet et de confiance, conservé hors du dépôt, lancez

```bash
cargo run --locked --offline -p reborn-import -- "$HOME/apks/jeu.apk"
```

Le cache par défaut est `$HOME/iav-cache`. Pour garder un cache existant ou essayer une autre version, indiquez un nouveau dossier en deuxième argument.

```bash
cargo run --locked --offline -p reborn-import -- "$HOME/apks/jeu.apk" "$HOME/iav-cache-essai"
```

## Prérequis

- Linux, Rust stable avec les verrous de fichiers de la bibliothèque standard (1.89 ou ultérieur), Cargo et les dépendances du workspace déjà disponibles pour la compilation hors ligne.
- Python 3 accessible par `python3`, avec `zipfile`, `hashlib` et zlib. Le mode de test utilise également `lzma`. Aucun paquet pip. Le binaire compilé travaille hors ligne.
- Un dossier personnel accessible en écriture, hors de toute arborescence Git. Prévoir de la place pour les blobs décompressés, les fichiers AMZ et les sorties converties. Une archive entière peut tenir en mémoire à la fois.

Le premier import APK exige une destination absente ou vide. Le programme refuse un cache associé à un autre APK, même si les noms des deux fichiers sont identiques. Dans un worktree agent, préfixer les commandes Cargo par `bash tools/agent.sh env` et toujours préciser un cache temporaire privé.

## Vérification et reprise

La progression sur la sortie d’erreur indique le groupe en cours puis le nombre de blobs traités. À la fin, vérifier le code de sortie zéro et le bilan affiché. `index.json` est publié en dernier. Les entrées `failed` signalent des sprites sans texture décodable, dont les en-têtes sans pixels connus du [bilan d’extraction](../research/16-extraction-complete.md).

Après interruption, relancer **la même commande**. Conserver `.import-v1/` et `blobs/`. L’importeur compare le SHA-256 de l’APK et vérifie les empreintes locales des fichiers de chaque groupe. Il réextrait les groupes manquants ou altérés, puis recalcule les conversions et remplace uniquement les fichiers différents. Un verrou exclut les autres imports simultanés. Les remplacements sont atomiques par fichier. Attendre la fin avant d’ouvrir le jeu.

En cas d’erreur, vérifier l’espace disponible, les permissions et la présence des groupes 21, 22 et de `assets/iav_data.amz`. Pour repartir de zéro, sélectionner un dossier vide. Ne pas publier ni ajouter à Git le cache, ses index ou l’APK.

## Contenu et limites

- `blobs/` conserve les entrées [AuroraX](../research/02-assets-formats.md) et les fichiers bruts 0 et 999. Les morceaux numériques sont réassemblés dans l’ordre de leur suffixe à trois chiffres. Les entrées ZIP sans rapport avec ces groupes ou l’AMZ sont ignorées.
- `tables/` contient les tables de l’archive 21 via le lecteur [XOR32](../research/06-xor32.md), sauf `21_010.bin` déjà en clair. `lang/` conserve les fichiers de langue binaires. Le contrôle de taille des tables et la lecture d’au moins une entrée par langue ne garantissent pas la validité de chaque enregistrement.
- `textures/`, `meta/` et `contact/` contiennent les PNG, leurs en-têtes et les planches de vignettes.
- `amz/` contient les entrées des ZIP intégrés à [l’AMZ](../research/07-amz-data.md), avec les barres obliques remplacées par des tirets bas. Les collisions sont refusées. Le lecteur ne compare pas le résultat au catalogue texte interne. Aucune conversion audio en WAV ni récupération de DLC.
- Le contrôle CRC du ZIP externe et les empreintes de reprise détectent des erreurs accidentelles. L’importeur ne vérifie pas la signature Android et ne limite pas la mémoire de décompression. Utiliser uniquement des fichiers de confiance.

L’ancien mode reste disponible pour un dossier de fichiers `.bin` déjà extraits, avec un cache distinct. Sans arguments, il lit `~/iav-extracted`. Si le troisième argument manque, il cherche aussi `~/apks/iav_assets/assets/iav_data.amz`. La reprise par groupe concerne le mode APK.

```bash
reborn-import dossier_extrait dossier_cache [iav_data.amz]
```

## Mode de test synthétique

```bash
bash tools/agent.sh env cargo test --locked -p reborn-import
```

Les tests d’intégration construisent leurs propres APK temporaires dans `/tmp` et exécutent le binaire avec un HOME de test. Ils n’utilisent aucun fichier du jeu. Hors branche agent, omettre le préfixe `bash tools/agent.sh env`.
