# Import local depuis un APK

## Préparer le client depuis la racine du dépôt

La commande suivante importe l’APK dans un dossier privé, génère la
correspondance des glyphes puis vérifie la présence des fichiers du logo et
des atlas de P55. Conserver le chemin affiché par l’import pour les lancements
suivants. La même commande accepte un cache de reprise issu du même APK.

```bash
cache_iav=$(mktemp -d /var/tmp/reborn-p55.XXXXXXXX)
./dev prepare ~/apks/iav-offline.apk "$cache_iav"
REBORN_P55_LANG=0 ./dev run "$cache_iav"
```

La variable de langue sert à reproduire le contrôle anglais. Pour la locale
du système, lancer `./dev run "$cache_iav"`. La vérification de présence ne
garantit pas la couverture de chaque langue par la police.

## Ressources de démarrage

L'écran de démarrage (fond bleu + logo Gameloft) provient des ressources
Android de l'APK. Pour l'extraire dans un cache existant sans réimporter les
archives de jeu :

```bash
cargo run -p reborn-import -- --splash ~/apks/<jeu>.apk ~/iav-cache
```

Cela écrit `cache/splash/logo.png` et `cache/splash/background.json` (couleurs
et angle du dégradé lus dans le XML binaire).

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

### Variante BSprite ETC1 à plan couleur seul

Après l’essai du décodeur BSprite habituel, l’importeur reconnaît aussi les
textures ETC1 contenant exactement un plan couleur, sans plan alpha séparé.
Il vérifie que `image_size` vaut `width * height / 2`, que les dimensions sont
multiples de quatre et que la taille du blob correspond exactement au plan.
Selon la disposition observée, le début du plan est à `header_len` ou quatre
octets avant ; tout autre blob incomplet reste signalé dans `index.json`.
Cette variante est convertie avec un alpha opaque (255). L’absence de plan
alpha est une inférence de confiance moyenne basée sur les longueurs et les
en-têtes observés, sans comparaison visuelle indépendante.

Sur l’APK P3 réimporté dans un cache temporaire, cette prise en charge a fait
passer les textures de 149 à 275 et les échecs de conversion de 131 à 5. Les
31 tables et 16 fichiers de langue sont restés inchangés. La vérification E7 du 26 décembre 2026 corrige le diagnostic des cinq
échecs. Trois blobs indiquent des dimensions et s’arrêtent avant les pixels.
Deux contiennent un PNG indexé 1 × 1 dont la ligne décompressée s’arrête au
filtre. Aucun des cinq ne contient un plan ETC1 incomplet identifiable.
Les cinq restent dans `failed`. Voir la [preuve de structure](../research/50-finalisation-donnees.md).

Pour vérifier un import, définir `IAV_CACHE` dans le shell avec le chemin du
cache importé, puis lancer les contrôles suivants.

```bash
python3 tools/audit_donnees.py --cache "$IAV_CACHE"
IAV_CACHE="$IAV_CACHE" bash tools/agent.sh env cargo test --locked -p reborn-formats verifies_local_cached_tables
```

Le premier compare l’index au disque et recense les API. Le second exige
les 31 tables quand la variable est fournie et compare le réencodage aux
octets source. Le contrôle E7 retrouve 275 PNG et 275 métadonnées pour 280
candidats, 31 tables sur 31 et 16 langues identiques au cache de référence.

L’ancien mode reste disponible pour un dossier de fichiers `.bin` déjà extraits, avec un cache distinct. Sans arguments, il lit `~/iav-extracted`. Si le troisième argument manque, il cherche aussi `~/apks/iav_assets/assets/iav_data.amz`. La reprise par groupe concerne le mode APK.

```bash
reborn-import dossier_extrait dossier_cache [iav_data.amz]
```

## Mode de test synthétique

```bash
bash tools/agent.sh env cargo test --locked -p reborn-import
```

Les tests d’intégration construisent leurs propres APK temporaires dans `/tmp` et exécutent le binaire avec un HOME de test. Ils n’utilisent aucun fichier du jeu. Hors branche agent, omettre le préfixe `bash tools/agent.sh env`.
