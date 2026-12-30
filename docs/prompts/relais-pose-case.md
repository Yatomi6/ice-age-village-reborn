# Consigne agent · `pose-case` (écart H1, reprise)

Tu travailles dans le worktree `agent/pose-case` du dépôt Rust
`ice-age-village-reborn`. Branche déjà créée : `agent/pose-case`.
Tranche 1 encore **ouverte**.

Travaille **en français**. Lis, dans cet ordre, avant d'écrire une ligne :

**Commence par ton digest** (une page par écart, déjà établi + ce qui reste ouvert) : [H1-pose](../evidence/H1-pose.md).

1. `AGENTS.md` — règles absolues (aucun asset ni texte propriétaire dans Git,
   rien d'inventé).
2. `docs/progress/board.md`, `docs/progress/reprise-tranche-1.md`.
3. `docs/progress/ecarts-tutoriel.md` — ta ligne : **H1**.
4. `docs/prompts/relais-tutoriel.md` (§ méthode).
5. `docs/progress/relais-pose-habitat.md` — **le lot précédent est fusionné
   dans `main`** : lis-le en entier, c'est ton point de départ.
6. `research/97-pose-habitat.md`, `research/81-marche-placement.md`,
   `research/85-effets.md`, `research/80-tutoriel-habitat.md`,
   `research/86-consigne-animal.md`.
7. `UNKNOWNS.md` — **U034, U035, U036**, ouvertes par ce lot.

**Aucune vérification visuelle n'est demandée** : tu n'as pas à capturer
l'écran ni à comparer à l'original. Toutes tes valeurs viennent des fichiers de
l'APK (binaire décompilé, tables, `.LANG`, assets). C'est **le propriétaire**
qui juge le rendu à l'écran et signale ce qui ne va pas : ton rôle est de
rendre chaque valeur traçable jusqu'à sa source.

## Le point de départ : rien n'a changé au résultat

Le lot précédent a rejoué la chaîne décodée (`004d68c0` / `00498d84` →
`004da8c4` → `00531dc4` → `0065d4f0` ×2) et conclu que **le cœur suit déjà le
binaire** : la case rendue reste **`(8, 3)`**, identique avant et après. Un
seul cas limite a été corrigé (`market_anchor` sans empreinte libre du bit
`0x400`).

**Le propriétaire constate que rien n'a vraiment été fait : l'écart H1 est
toujours là.** Le travail déjà fait n'est donc pas à refaire, il est à
**dépasser**.

## Ce que tu dois faire

La piste laissée ouverte par le lot précédent, par ordre de valeur :

1. **Le filtre de création de `004bba68` (U034).** Si la branche filtrée est
   prise (seuil 41, 55, 69 ou 97), les objets du carré 42 × 42 — dont le mur en
   `(4, 3)` et les routes — ne sont pas créés et **la proposition devient
   `(4, 3)`**. Tout dépend des valeurs de `UI+0xa14` et de `w20` (`004c45xx`)
   au **démarrage d'un profil neuf**. Tranche cette question : lis ces champs
   au point d'entrée, ou établis par les appelants quelles valeurs ils prennent
   sur un lancement neuf. C'est **la piste la plus probable** de l'écart.
2. **`004c6014` et les déverrouillages supplémentaires (U035)** :
   `00832a04`/`00832a34` et le retour de `004ba74c` sur une sauvegarde neuve.
3. **Cherche aussi ce qui, dans l'original, *déplace* la case** : ce n'est pas
   forcément la recherche elle-même. Le lot précédent signale que la case de
   départ passée par le client (`GRID.cell(CENTER)`) doit suivre `00497504`
   sur la **caméra réelle** : vérifie `00497504` et ce qui alimente l'origine
   de recherche. Un décalage de caméra suffit à déplacer la case proposée pour
   un même algorithme.

⚠️ Ne « répare » pas l'algorithme pour coller à une valeur attendue que tu
n'aurais pas prouvée : la conclusion du lot précédent est que la recherche
elle-même est fidèle. Si la preuve manque, **pas de code** et entrée `UNKNOWNS`.

## Fichiers que tu as le droit d'écrire

- `crates/reborn-core/src/village.rs`
- un nouveau fichier sous `crates/reborn-core/src/` (préfixe `placement`), à
  déclarer dans `lib.rs`
- `crates/reborn-core/src/tutorial.rs` **uniquement** si la case de départ
  (`first_habitat_anchor`) doit y être corrigée — signale-le explicitement
- `research/104-pose-case.md` (numéro réservé pour toi)
- `docs/progress/relais-pose-case.md`

**Interdits** (un seul écrivain par chemin) : tout
`crates/reborn-app/src/loading/**`, `crates/reborn-core/src/{quests,anim,
progression,breeding,shop,audio}.rs`, `tools/**`.

**Fichiers partagés réservés à l'intégrateur** — ne les modifie pas, décris
les changements souhaités dans ton fichier de progression :
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md`, `docs/progress/board.md`, `main.rs`.

## Méthode (règle d'or : on n'invente rien)

1. **Reproduis** :

   ```bash
   ./dev doctor
   REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
   ```

   Le journal affiche la case proposée
   (`Contrôle P19 depuis [4, 7] vers (8,3), sans achat.`). Sur cette branche
   `agent/*`, `./dev` bascule seul sur `tools/agent.sh env` (profil et journal
   dans `~/.local/state/reborn/agent/pose-case/`).
2. **Outils de lecture locale** :

   ```bash
   python3 tools/loupe.py  <export.txt>  --find 0x801
   python3 tools/appels.py <dossier|fichier> 0x4c45d8 --arg 2
   python3 tools/champs.py <dossier|fichier> 0xa14 --ecritures --origines 2
   ```
2. **Cherche d'abord dans le dump des fonctions** (bien plus rapide que Ghidra,
   ~1,8 s, aucun verrou) : le dump texte des 20 233 fonctions est dans
   `~/tmp/reborn-exports/all.txt`, hors dépôt (voir
   [105](../../research/105-dump-fonctions.md)).

   ```bash
   python3 tools/cases.py --addr 0x<adresse> --show --lines 40
   python3 tools/cases.py --find 0x<constante>       # qui manipule cette valeur
   python3 tools/cases.py --str Mainstore            # qui cite cette chaîne
   python3 tools/cases.py --called-by 0x<adresse>    # qui appelle cette fonction
   ```

   Ghidra n'est appelé **que** si le dump ne répond pas : adresse absente,
   décompilation en échec, appel indirect à vérifier. Le projet Ghidra est
   verrouillé en exclusif : un seul processus à la fois, et **jamais de copie**
   (`cp -a` de 744 Mo) — la lecture `-readOnly` directe suffit.

4. **Ghidra en lecture seule** directement sur le projet partagé (jamais de copie) :

   ```bash
   /home/yatomi/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless \
     /home/yatomi/tmp/ghidra_proj_shop iav -process libiceage.so -noanalysis -readOnly \
     -scriptPath tools/ghidra -postScript DecompAt.java 0x<adresses...>
   ```

   Scripts : `Info.java`, `ListFns.java`, `DecompAt.java`, `DecompXrefs.java`,
   `FindStr.java`, `NearFn.java`, `MemVal.java`, `MemStr.java`. Base d'image
   `0x100000`. Le désassemblage brut reste autorisé et souvent plus utile ici
   (`llvm-objdump -d --start-address/--stop-address`). Sorties **hors du
   dépôt**.
4. `research/97-pose-habitat.md` contient déjà les adresses récurrentes : pars
   de là, ne re-décompile pas ce qui est établi.
5. Consigne les preuves dans `research/104-pose-case.md` **avant** de coder.

## Livrables

1. Le correctif **ou** la démonstration sourcée que la valeur reste `(8, 3)` et
   que l'écart vient d'ailleurs (nomme la branche manquante).
2. Tests unitaires déterministes pour tout ce qui change.
3. `research/104-pose-case.md`.
4. `docs/progress/relais-pose-case.md` : commandes exactes, résultat de chaque
   piste, ce qui reste non vérifié, entrées `UNKNOWNS` levées ou proposées
   (texte exact pour l'intégrateur).
5. `./dev check` vert.
6. Commits **par responsabilité**. Termine par `git log --oneline main..HEAD`.
7. Ne pousse pas, ne fusionne pas, n'intègre pas : **c'est l'intégrateur qui
   fusionne**. Termine ta réponse par le **SHA complet** (`git rev-parse HEAD`)
   de ton dernier commit et la liste des chemins touchés.

Ne déclare rien « validé » : seul le propriétaire valide.

**Commande de lancement du jeu** (à recopier dans ta réponse finale, avec ce que le propriétaire doit voir) :

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
