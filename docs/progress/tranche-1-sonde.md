# Chercher dans les décompilations locales

Les outils lisent les exports C existants sans lancer Ghidra ni écrire de
fichier. Passer un export ou un dossier contenant des fichiers `.txt`,
`.log` ou `.c` au premier niveau. Les résultats restent privés. Ajouter
`--json` pour les traiter en Python. Les chemins et lignes sont ceux des
exports locaux. Les numéros peuvent changer lors d’une nouvelle exportation.

## Qui demande un changement d’état ?

```bash
D=/tmp/reborn-t1
python3 tools/champs.py "$D" 0xd0c --ecritures --origines 2
python3 tools/champs.py "$D" 0xd10 --valeur 2
python3 tools/champs.py "$D" 0xd10 --valeur 3
```

La première requête repère une écriture dans `0x00495fd0`. Sur les exports
examinés, deux affectations de la même variable locale précèdent le stockage.
Lire le bloc autour du stockage avant d’en retenir une. La deuxième requête
montre une transmission du deuxième argument de `0x004a5b58` depuis
`0x004a5bb0`. La troisième retrouve aussi des écritures directes, invisibles
si on cherche seulement les appelants de la fonction intermédiaire.

Sans filtre, `champs.py` donne également les lectures, comparaisons et calculs
d’adresse. `--base param_1` et `--fonction 0x495fd0` réduisent le périmètre.
Un décalage identique ne garantit jamais le même type d’objet. Seules les
formes explicites de type `*(T *)(base + entier)` avec un identifiant simple
et les sommes simples sont reconnues. Les indices de tableau sont exclus.
Les comparaisons sont détectées quand le champ est à gauche. Les affectations
antérieures sont des candidates lexicales, y compris dans les branches
mutuellement exclusives. La recherche par valeur suit les entiers positifs
ou nuls écrits littéralement, sans calculer d’expression. Elle remonte un
niveau par défaut. `--origines N` suit soit les variables locales, soit les
paramètres directs `param_N` sur au plus cinq niveaux.

## Qui appelle cette fonction et que manque-t-il ?

```bash
python3 tools/appels.py "$D" 0x4a5b58 --arg 2
python3 tools/appels.py "$D" 0x74534c --depuis 0x4a5bb0
python3 tools/appels.py "$D" arm_561ab0 --sortants
python3 tools/appels.py "$D" 0x495fd0 --manquants
```

La première commande donne les valeurs du deuxième argument et les branches
détectées par [Loupe](tranche-1-loupe.md). La seconde donne un chemin statique
de longueur minimale entre deux fonctions. Les deux dernières permettent de
lister les appels sortants et de repérer les cibles sans corps disponible.
Une cible absente peut aussi être une fonction externe ou une macro Ghidra.

Les formats attendus sont ceux de DecompAt, DecompXrefs, UiArmDecomp et
UiSlice. Les sections incomplètes sont ignorées et les fragments `arm_…` ou
`slice_…` restent séparés des fonctions à la même adresse. Les corps
identiques après masquage des commentaires et littéraux sont regroupés par
identifiant. Les appels indirects et noms ambigus ne sont pas résolus.
Un chemin statique ne prouve ni l’exécution ni l’ordre temporel des écrans.
Le code de retour vaut 0 avec résultat, 1 si la recherche est vide et 2 en
cas d’argument ou fichier invalide.

## Vérification

```bash
python3 -m unittest discover -s tools -p 'test_infra_sonde.py'
./dev check
```

Les exemples utilisent les journaux privés de la tranche 1. Les tests sont
synthétiques et indépendants du cache. Les deux commandes s’appliquent à
d’autres écrans en changeant les exports, les adresses et les décalages.
