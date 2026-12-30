# Instructions permanentes pour agents IA

> **OBLIGATOIRE avant de terminer un lot** : recopier dans ta réponse finale la
> commande de lancement du jeu et ce que le propriétaire doit voir :
> `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
> (depuis la racine du dépôt). Sans elle, le propriétaire ne peut pas juger ton
> travail. Ajoute aussi le SHA complet de ton dernier commit.


## Mission
Faire de **Ice Age Village: Reborn** une réimplémentation **1:1 en Rust** d'Ice Age Village : mêmes visuels (assets, polices et sons originaux), même comportement, mêmes chiffres, mêmes sauvegardes. Cible 1 : application Linux ; cible 2 : APK Android.

## Règle d'or : on n'invente rien
1. Chaque élément visible ou valeur de jeu (texte, image, position, couleur, constante, règle) doit venir d'une source : **fonction décompilée** (adresse Ghidra), **table `21_0xx`**, **clé `.LANG`** ou **asset de l'APK**.
2. Sans source, on **n'écrit pas** de valeur par défaut ni de repli : on inscrit une entrée dans [`UNKNOWNS.md`](UNKNOWNS.md) et on signale le blocage.
3. Aucun écran, texte ou comportement « en attendant » ne peut être présenté comme le jeu. Le client ne doit pas afficher d'interface non sourcée.
4. Les anciennes fiches et validations archivées sous `docs/archive/` ne sont pas des preuves.

## Règles absolues
1. **Jamais** de code Gameloft ni d'assets/textes/sauvegardes propriétaires dans le dépôt Git. Les assets originaux (textures, sons, polices, textes `.LANG`, tables de jeu) sont chargés à l'exécution depuis un cache local hors dépôt alimenté par l'APK possédé par l'utilisateur.
2. Le dépôt GitHub est **public** depuis le 26 décembre 2026. Aucun contenu propriétaire ne doit y entrer : APK, assets extraits, tables, textes `.LANG`, sons, sauvegardes et secrets restent **hors du dépôt** (`~/apks`, `~/iav-extracted`, `~/iav-cache`, `local-assets/`, `/tmp/...`). Vérifier `.gitignore` et `tools/infra/guard.py` avant chaque commit.
3. Ne pas déployer de service payant ni d'API payante sans autorisation.
4. Le contenu reste **data-driven** : les tables originales vivent dans le cache local ; le moteur ne code pas les valeurs en dur.

## Fin de lot : la commande de lancement est obligatoire

Tout agent qui termine un lot **termine sa réponse** par la commande exacte de
lancement du jeu, recopiée en clair, et la liste de ce que le propriétaire doit
voir à l'écran :

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Un lot sans cette commande n'est pas vérifiable : le propriétaire ne peut pas
le juger.

## Reprendre une tranche et consulter les exports Ghidra

Au début de la session, lire le [tableau de bord](docs/progress/board.md), la
fiche de reprise de la tranche active et **le digest de l'écart traité**
([`docs/evidence/`](docs/evidence/README.md), une page : déjà établi, ouvert,
fichier à modifier).

**Le dump des 20 233 fonctions décompilées est la première source**
([105](research/105-dump-fonctions.md)) : `~/tmp/reborn-exports/all.txt`, hors
dépôt. Aucun Ghidra à lancer, aucun verrou, 1,8 s par requête :

| Question | Commande |
|---|---|
| Que fait une fonction ? | `python3 tools/cases.py --addr 0x4cff30 --show --lines 40` |
| Qui manipule cette valeur / cite cette chaîne ? | `python3 tools/cases.py --dossier 0x86` |
| Qui appelle qui ? | `python3 tools/cases.py --tree 0x4cff30 --depth 2` |
| Où est-ce déjà réimplémenté ? | `python3 tools/correspondance.py --lookup 0x4cff30` |
| Qui fait quoi, en français ? | `python3 tools/resumes.py --query prix` |

`correspondance.py` lit `docs/evidence/correspondance.json` (1 447 adresses,
277 réimplémentées). `resumes.py` lit les 3 513 résumés en une ligne du dump.
Un **résumé est une piste, jamais une preuve**.

Ghidra ne sert que si le dump ne répond pas (adresse hors de toute fonction
détectée, décompilation en échec, appel indirect). Alors : `-noanalysis`
**obligatoire** (sinon `-process` rejoue 20 min d'analyse), `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop` (verrouillé en exclusif : un seul
processus à la fois), et `DecompNew.java` — qui crée la fonction — exige une
copie jetable du projet.

| Question | Commande (exports texte locaux) |
|---|---|
| Dans quel `case` apparaît une constante ou un appel ? | `python3 tools/loupe.py /tmp/reborn-t1/p1-p62.txt --find 0x51b` |
| Qui appelle cette fonction et que vaut son deuxième argument ? | `python3 tools/appels.py /tmp/reborn-t1 0x4a5b58 --arg 2` |
| Qui écrit dans ce champ et d'où vient la valeur ? | `python3 tools/champs.py /tmp/reborn-t1 0xd10 --ecritures --origines 2` |

[Loupe](docs/progress/tranche-1-loupe.md) prend des fichiers.
[Appels et Champs](docs/progress/tranche-1-sonde.md) acceptent aussi un
dossier. Chaque script propose `--help` et `--json`.

Relire les lignes indiquées et vérifier les branches avant de conclure. Une
affectation candidate ou un chemin statique ne prouve pas l'exécution. Si la
recherche est vide, vérifier la couverture du dump. Garder les sorties hors
Git.

## Structure du dépôt
- `crates/reborn-formats/` — parseurs Rust des formats Gameloft.
- `crates/reborn-import/` — import APK → cache local.
- `crates/reborn-core/` — moteur de jeu déterministe, sans rendu (conservé).
- `crates/reborn-render/` — primitives de composition, glyphes, export SVG.
- `crates/reborn-app/` — coquille client Linux (aucun écran de jeu inventé).
- `research/` — notes de rétro-ingénierie, sources, inventaires JSON.
- `tools/` — scripts Python d'analyse/extraction et d'infrastructure.
- `docs/` — architecture, guides, décisions, progression active, archives.
- `docs/archive/` — historique de la période précédente (sans valeur de preuve).
- `server/` — futur backend multijoueur (vide, reporté).
- `assets/` — vide : aucun asset propriétaire dans le dépôt.
- `UNKNOWNS.md` — registre des éléments non décodés (à tenir à jour).

## Méthode de progression
- On suit **le parcours du joueur**, par **tranches verticales**, une seule à la fois. Ordre : démarrage → village/HUD → interactions du monde → quêtes → boutique → inventaire/collections → nurserie → autres panneaux → boucle de jeu.
- Tableau de bord : [`docs/progress/board.md`](docs/progress/board.md). Chaque tranche : décoder (spec sourcée) → implémenter → comparer à l'original (captures privées hors dépôt) → essai du propriétaire.
- **Une tranche n'est terminée** que si : sources présentes, comparaison visuelle avec l'original, interactions vérifiées, et essai par le propriétaire. Les tests automatiques ne suffisent pas.
- Mettre à jour `PROGRESS.md` et le tableau après chaque étape significative, et `UNKNOWNS.md` pour toute inconnue.
- À chaque jalon que le propriétaire peut tester, lui indiquer le moment et la commande terminal exacte à lancer (ex. `./dev run ~/iav-cache`). L'APK et le cache local sont la source ; les captures de l'original ne sont qu'un contrôle visuel optionnel.
- Toute découverte de format ou de fonction est documentée dans `research/` avant d'être codée.

## Commandes utiles
```bash
mise use rust               # toolchain Rust
./dev doctor                # prérequis
./dev check                 # garde-fous, liens, build, tests, Clippy, Python
./dev build
./dev run [cache]           # coquille de diagnostic
./dev smoke                 # test graphique synthétique (xvfb-run -a)
./dev agent start|status|conflicts|finish|integrate
```

## Conventions techniques
- Rust stable, `cargo fmt` / `cargo clippy`, tests `cargo test`.
- `reborn-core` sans dépendance rendu/DOM ; le temps est injecté (`now_fn`) pour des tests déterministes.
- Toute constante reprise de l'original garde sa provenance (fichier/table extraite, adresse Ghidra, test en jeu) et son niveau de confiance.
- Les sauvegardes au format original (`IceAge*`) restent la référence ; aucun complément de progression inventé n'est réintroduit sans décision.

## Travail simultané et intégration
- Lire `git status --short` avant chaque étape. Préserver les travaux en cours des autres agents, y compris les fichiers non suivis.
- Un seul écrivain par chemin. Les fichiers partagés (`Cargo.toml`/`Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`, `main.rs`) restent à l'intégrateur.
- Pour une tâche isolée : `bash tools/agent.sh start <tache>` crée une branche `agent/<tache>` dans un worktree voisin ; lancer les commandes avec `bash tools/agent.sh env ...`. Le cache partagé reste en lecture seule ; tester les écritures dans des dossiers temporaires privés.
- Consigner résultat, commandes et limites dans `docs/progress/<tranche>.md`, commiter par responsabilité, puis `./dev agent finish` (SHA complet).
- L'intégrateur fusionne un SHA à la fois depuis main propre (`./dev agent integrate <nom> <SHA>`), relit le diff puis relance `./dev check`. Aucune suppression de worktree modifié, aucun push forcé.
- Exécuter `./dev check` avant livraison. Les tests doivent fonctionner sans cache utilisateur.

## Vérifications
- `bash tools/check.sh` : garde Git, liens Markdown locaux, format des modules techniques, build, tests, Clippy, tests Python.
- `python3 -m unittest discover -s tools -p 'test_infra*.py'`.
- Pour les lecteurs JSON techniques : `REBORN_FUZZ_RUNS=100000 cargo test -p reborn-app fuzz_`.
- Garder instantanés, profils, journaux, captures et mesures hors du dépôt.
