# Tranche 1 — détecter les contours roses

Le test Linux utilise le chargeur et le dessin de `loading.rs` sur un fond
noir de mêmes dimensions, dans un répertoire temporaire. Le cache reste en
lecture seule. Aucune capture n'est écrite. Le test suppose un texte blanc
sur noir et échoue si tout est noir ou si un pixel a R > V et B > V.
Il faudra revoir ce critère si le panneau reçoit des éléments colorés.

Depuis la version à contrôler, avec un affichage graphique disponible, lancer

```bash
cargo run --locked -p reborn-app --example check_loading_font -- ~/iav-cache
cargo test --locked -p reborn-app --example check_loading_font
```

Vérifié en 1280 × 720 sous Xvfb avec rendu logiciel. Le contrôle détecte la
régression de `365d65c`. En chargeant à la compilation le module de travail
de main qui convertit la clé magenta avant l'envoi au GPU, il passe.
La conversion est documentée dans [la recherche 45](../../research/$(basename "$(ls research/45* | head -1)")) au §4.1.
Le correctif intégré dans `42aaf06` limite cette conversion au format `0x4444`.
Le test ne valide ni le choix de police ni la position du texte.
La recette visuelle reste à faire avec `./dev run ~/iav-cache`.

## Repérage dans les exports Ghidra

Depuis la racine du worktree, chercher une constante puis examiner les appels
du cas voulu, sans relancer Ghidra. Les fichiers restent privés.

```bash
python3 tools/loupe.py /tmp/reborn-t1/p1-p62.txt --find 0x51b
python3 tools/loupe.py /tmp/reborn-t1/p1-p62.txt --case 0xb
python3 tools/loupe.py /tmp/reborn-t1/p1-p62.txt --case 0xb --find 0x51b
```

La dernière commande ne produit aucune ligne sur l'export local examiné et
renvoie 1. La première trouve cinq occurrences, dont celle de la ligne 507
dans le cas 0x12. Une sortie `L451[default] > L892[0xb]` désigne deux
switch imbriqués et donne les lignes de leurs déclarations. Le filtre vise
le cas le plus interne. Les labels de cas consécutifs sont regroupés.
Les sorties `goto` donnent la ligne de la cible si elle figure dans la même
section. Plusieurs fichiers sont acceptés, ainsi que `--json` pour une
sortie JSON par ligne. Le code de retour vaut 0 avec résultats, 1 sans
résultat, 2 en cas d'erreur de lecture ou d'arguments.

Lecture lexicale des exports C structurés avec accolades et cas numériques
positifs ou nuls. Les appels directs sont reconnus si le nom et la parenthèse
ouvrante sont sur la même ligne. Le filtre ne suit ni les sauts, ni la
poursuite d'un cas vers le suivant, ni les appels indirects. Un appel hors
case peut rester accessible depuis la branche. Vérifier le flot avant de
conclure. Les chaînes et commentaires sont exclus de la recherche.

Tests synthétiques et contrôle du dépôt

```bash
python3 -m unittest discover -s tools -p 'test_infra_loupe.py'
./dev check
```
