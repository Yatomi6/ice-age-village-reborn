# Consigne · lot `suite-apres-dialogue-3` — refaire la recherche après le second dialogue

Worktree `agent/suite-apres-dialogue-3`. Tranche 1 ouverte. **Un seul point, et
cette fois : d'abord la preuve, ensuite le code.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-suite-quete.md` et `research/135-suite-quete.md` (le lot
précédent — **son résultat visuel est refusé**), puis
`docs/progress/relais-suite-dialogue-2.md` et `research/131-suite-dialogue-2.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire

> « Par rapport à ce qu'il se passe après le second dialogue, **ce n'est pas
> ça**. Il faut que l'agent cherche mieux et **n'invente pas** ce qu'il se
> passe. »

Le lot `suite-quete` a peint une **consigne de bulle + flèche sur l'onglet des
quêtes**. Le propriétaire dit que ce n'est pas ce que fait l'original.

Son propre relais disait déjà, à demi-mot, qu'il n'avait pas de source :

- les bulles `TutorialsTutorial_Quest_*` existent dans les `.LANG` mais
  **aucune des 20 233 fonctions** ne les cite — le script de tutoriel de quête
  n'est pas dans le dump ;
- le panneau de quête `006ce860` (feuille 8 = `blobs/19_008.bin`) **n'est pas
  décodé** ;
- `006ca48c` ne montre rien (le message `Quest_NewQuest` est construit puis
  libéré, la clé est absente des 16 `.LANG`).

Autrement dit : il a peint une surface plausible sans preuve qu'elle apparaît à
ce moment. **Ne recommence pas comme ça.**

## Ce qu'il faut faire

1. **Partir de ce qui est prouvé** : `006c57b8` → `006c9af0` → `006ca0c0`
   (prérequis) → `006ca48c` (ouverture de quête) ; à niveau 2, la seule quête
   de `21_003` qui passe est `Breeding1`.
2. **Chercher ce que l'original change à l'écran** à cet instant, en partant des
   fonctions qui écrivent, pas des surfaces supposées : qui écrit
   `UI+0x15xx` / l'état de l'onglet de quête / le compteur de quêtes ? Qui
   ouvre la **nurserie** (panneau ou accès) ? Quels **drapeaux** de quête sont
   posés (`UI+0x240`, `+0x1c0`, `+0x1150`, …) ?
3. **Vérifier la voie par l'objet de la quête** : la quête `Breeding1` de
   `21_003` porte des champs (type, cible, récompense). Ramène-les à ce qui est
   affiché (déjà décodé pour les quêtes du tutoriel : `research/86`, `92`).
4. **Ne peins rien sans preuve.** Si la surface reste introuvable, le livrable
   est la liste des pistes explorées, la preuve du maillon manquant, et une
   entrée `UNKNOWNS` précise (fonction, champ, ce qui reste à décompiler).
   Une note seule vaut mieux qu'un rendu faux.

## Outils

```bash
python3 tools/cases.py --addr 0x6ca48c --show
python3 tools/cases.py --addr 0x6ce860 --show
python3 tools/cases.py --called-by 0x6ca48c
python3 tools/resumes.py --query quête
python3 tools/correspondance.py --lookup 0x6ca48c
```

Dump : `~/tmp/reborn-exports/all.txt` (20 233 fonctions). Ghidra seulement s'il
ne répond pas — commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire,
`-readOnly` sur `/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une
copie jetable). ⚠️ `/tmp` est un tmpfs de 7,5 Go : vérifie l'espace, supprime ta
copie après.

Pour la table `21_003` (définitions de quêtes) : `~/iav-cache/tables/21_003.bin`,
`research/localization-catalog.json` pour les clés.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/quest.rs`, `loading/hud.rs`, `loading/intro.rs`,
`crates/reborn-core/src/quests.rs`, `crates/reborn-core/src/tutorial.rs`,
`research/137-suite-apres-dialogue-3.md`,
`docs/progress/relais-suite-apres-dialogue-3.md`.

**Interdits** : `loading/village.rs`, `walkers.rs`, `birds.rs`, `market.rs`,
`coin_price.rs`, `companion.rs`, `level_up.rs`,
`crates/reborn-core/src/{village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

⚠️ Tu **reprends** le fichier `loading/quest.rs` créé par le lot refusé : corrige-le
ou retire ce qui n'est pas sourcé.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
jusqu'au second dialogue **et après**.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

**La règle de ce lot : preuve d'abord.** Chaque élément peint doit citer la
fonction et la branche qui l'affiche dans l'original ; sinon il n'est pas peint.
Note `research/137-suite-apres-dialogue-3.md`, fichier de progression. Commits
par responsabilité. **Ne pousse pas, ne fusionne pas** : termine par le **SHA
complet** (`git rev-parse HEAD`), le résultat de `./dev check`,
`git log --oneline main..HEAD` et la **commande de lancement du jeu** recopiée en
clair, avec ce que le propriétaire doit voir.

## Description du propriétaire (ce qu'il voit dans le vrai jeu)

> « Dans le vrai jeu, il y a **un dialogue avec Sid** avec **la quête au-dessus
> de son personnage** qui marche, dans une sorte de **bulle orange** sur
> laquelle **il faut cliquer**. »

À chercher en conséquence :

- le **porteur de quête marche** dans le village : c'est un acteur du circuit
  `QuestNPC` (`006cc45c`, `0071e1f8`, `006cc798`, table `01934c40`) — voir
  [le digest V1](../evidence/V1-marcheurs.md) et `walkers.rs` ;
- **au-dessus de lui**, une **bulle** (sprite/frame, probablement orange) avec
  un **marqueur de quête** — c'est très probablement la **consigne de quête**
  portée par l'acteur (`+0x354` est posé par `00532b50`, `+0x310` masque les
  objets, le slot `+0x60` de la vtable `01934c40` dessine) ;
- **cliquable** : le clic sur la bulle ouvre le dialogue de la quête
  (`Breeding1`), puis la quête devient active.

Cherche donc la bulle dans le **dessin de l'acteur** (pas dans le HUD), et le
test de clic qui l'accompagne. Le « dialogue avec Sid » est probablement le
dialogue d'acceptation de la quête.
