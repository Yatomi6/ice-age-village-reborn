# Consigne agent · `suite-niveau2` (sortie du tutoriel : niveau 2, second dialogue, fin réelle)

Tu travailles dans le worktree `agent/suite-niveau2` du dépôt Rust
`ice-age-village-reborn`. Branche déjà créée : `agent/suite-niveau2`.
Tranche 1 encore **ouverte** après l'essai propriétaire du 30 décembre 2026.

Travaille **en français**. Lis, dans cet ordre, avant d'écrire une ligne :

**Commence par ton digest** (une page par écart, déjà établi + ce qui reste ouvert) : [F-suite-niveau2](../evidence/F-suite-niveau2.md).

**Aucune vérification visuelle n'est demandée** : tu n'as pas à capturer l'écran ni à comparer à l'original. Toutes tes valeurs viennent des fichiers de l'APK (binaire décompilé, tables, `.LANG`, assets). C'est **le propriétaire** qui juge le rendu à l'écran et signale ce qui ne va pas : ton rôle est de rendre chaque valeur traçable jusqu'à sa source.


1. `AGENTS.md` — règles absolues (aucun asset ni texte propriétaire dans Git,
   rien d'inventé).
2. `docs/progress/board.md`.
3. `docs/progress/reprise-tranche-1.md`.
4. `docs/progress/ecarts-tutoriel.md` — puis la note finale, qui te concerne :
   « Conserver aussi les contrôles antérieurs de **U030** sur l'apparition des
   deux occupants, leur orientation, les effets de pose et les raccords du sol.
   Le retour du 30 décembre ne valide pas ces points. »
5. `docs/prompts/relais-tutoriel.md` — méthode générale.
6. Sources : `research/84-suite-dialogue.md`,
   `research/92-marcheurs.md` (§ « Suite de la file Habitat »),
   `research/82-file-habitat-animal.md`,
   `research/85-effets.md`, `research/93-tiroir-tutoriel.md`,
   `research/83-p19.md`.

## Périmètre exact

C'est le lot **le plus ouvert** du relais : la **sortie du tutoriel**.
Aujourd'hui le journal affiche `Exhausted`, ce qui ne signifie que la fin de
la file **locale** `Habitat` et `Animal` — pas la fin du tutoriel.

À établir et implémenter, dans cet ordre :

1. **Le déclencheur de la suite** : la file locale se vide → quel chemin réel
   du binaire enchaîne ensuite ? Tester la branche niveau 2
   (`004e7784`, `004e77c0` cas 2, `006c9ea4` avec −1, `004a9a58`,
   `004d1930`).
2. **Le passage au niveau 2** : condition, données du profil (`UI+4c0`
   `+280`), effet visible sur le village.
3. **Le second dialogue** (`004e7874`, attente de 1000 ms, séquence
   [`84-suite-dialogue.md`](../../research/84-suite-dialogue.md)), y compris le repositionnement du premier
   acteur en (8, 7) par `0073cdfc` et les directions 3 et 2 via `0071ed54`.
4. **La fin réelle du tutoriel** : ce qui l'écrit et ce qui s'affiche.
5. **Les contrôles U030 non validés** : apparition des deux occupants,
   orientation, effets de pose, raccords du sol.

Lots voisins **hors de ton périmètre** (attribués à d'autres agents en
parallèle) : M1–M2 (menu/nurserie), B1–B3 + B5–B6 (boutique P19),
V1–V3 + B4 + H2 (rendu/dessin du village), H1 (case proposée),
P1–P3 (panneau P6).

## Fichiers que tu as le droit d'écrire

- `crates/reborn-core/src/tutorial.rs`
- `crates/reborn-core/src/quests.rs`
- `crates/reborn-core/src/game.rs`, si l'état de progression doit y être
  exposé (aucun autre agent n'y touche)
- `research/99-suite-niveau2.md` (numéro réservé pour toi)
- `docs/progress/relais-suite-niveau2.md`

**Interdits** (un seul écrivain par chemin) : `loading/hud.rs`,
`loading/village.rs`, `loading/market.rs`, `loading/coin_price.rs`,
`loading/companion.rs`, `loading/intro.rs`,
`crates/reborn-core/src/village.rs`, `anim.rs`, `progression.rs`,
`breeding.rs`.

Si un changement s'impose dans un de ces fichiers, **ne l'écris pas** :
décris-le précisément dans `docs/progress/relais-suite-niveau2.md`
(fichier, fonction, comportement attendu) pour l'intégrateur.

**Fichiers partagés réservés à l'intégrateur** — ne les modifie pas, décris
les changements souhaités dans ton fichier de progression :
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md`, `docs/progress/board.md`, `main.rs`.

## Méthode (règle d'or : on n'invente rien)

1. **Reproduis d'abord** jusqu'à la fin de la file :

   ```bash
   ./dev doctor
   REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
   ```

   Sur cette branche `agent/*`, `./dev` bascule seul sur `tools/agent.sh env`
   (profil et journal dans `~/.local/state/reborn/agent/suite-niveau2/`).
   Lis le journal produit (`$REBORN_LOG_FILE`) : c'est lui qui montre
   `Exhausted` et les états d'acteurs.
2. **Décompile avant de coder** — outils en lecture seule :

   ```bash
   python3 tools/loupe.py  <export.txt>  --find 0x<constante>
   python3 tools/appels.py <dossier|fichier> 0x4e7784 --arg 2
   python3 tools/champs.py <dossier|fichier> 0x<offset> --ecritures --origines 2
   ```

   Exports absents ? Décompile directement sur le projet partagé (jamais de
   copie) :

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


   ```bash
   /home/yatomi/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless \
     /home/yatomi/tmp/ghidra_proj_shop iav -process libiceage.so -noanalysis -readOnly \
     -scriptPath tools/ghidra -postScript DecompAt.java 0x<adresses...>
   ```

   Scripts : `Info.java`, `ListFns.java`, `DecompAt.java`, `DecompXrefs.java`,
   `FindStr.java`. Base d'image `0x100000`. Sorties **hors du dépôt**.
3. **Un `Exhausted` n'est pas une preuve de fin.** La fin de la file locale
   `Animal` ne démontre ni le changement de niveau ni l'activation de la
   séquence finale (`research/92-marcheurs.md`).
4. **N'ajoute aucun complément de progression inventé.** Les sauvegardes
   `IceAge*` restent la référence ; `UNKNOWNS` U019 interdit de réintroduire
   un fichier de progression non sourcé.
5. Si la preuve manque : **pas de code**, propose une entrée `UNKNOWNS` dans
   ton fichier de progression, et avance sur un point indépendant du lot.
6. Consigne les preuves dans `research/99-suite-niveau2.md` **avant** de coder.

## Livrables

1. Le code de la transition (déclencheur, niveau 2, second dialogue, fin
   réelle), avec tests unitaires déterministes sur la machine à états
   (temps injecté via `now_fn`).
2. `research/99-suite-niveau2.md` : adresses, branches, chaîne de preuve,
   limites.
3. `docs/progress/relais-suite-niveau2.md` : résultat, commandes exactes,
   ce qui a été parcouru à l'écran, ce qui reste non vérifié, entrées
   `UNKNOWNS` proposées, changements souhaités ailleurs, **et une proposition
   de mise à jour du tableau de bord** (`docs/progress/board.md`) pour la
   ligne de la tranche 1.
4. `./dev check` vert.
5. Commits **par responsabilité** sur `agent/suite-niveau2`. Termine par
   le diff résumé (`git log --oneline main..HEAD`).
6. Ne pousse pas, ne fusionne pas, n'intègre pas : **c'est l'intégrateur qui
   fusionne**. Termine ta réponse par le **SHA complet** (`git rev-parse HEAD`)
   de ton dernier commit et la liste des chemins touchés.

Ne déclare rien « validé » : seul le propriétaire valide. Donne-lui la
commande exacte du jalon atteint.

**Commande de lancement du jeu** (à recopier dans ta réponse finale, avec ce que le propriétaire doit voir) :

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
