# Consigne agent · `sons-transitions` (U015 transitions de panneaux, U016 sons d'interface)

Tu travailles dans le worktree `agent/sons-transitions` du dépôt Rust
`ice-age-village-reborn`. Branche déjà créée : `agent/sons-transitions`.
Tranche 1 encore **ouverte**.

Travaille **en français**. Lis, dans cet ordre, avant d'écrire une ligne :

**Aucune vérification visuelle n'est demandée** : tu n'as pas à capturer l'écran ni à comparer à l'original. Toutes tes valeurs viennent des fichiers de l'APK (binaire décompilé, tables, `.LANG`, assets). C'est **le propriétaire** qui juge le rendu à l'écran et signale ce qui ne va pas : ton rôle est de rendre chaque valeur traçable jusqu'à sa source.


1. `AGENTS.md` — règles absolues (aucun asset ni texte propriétaire dans Git,
   rien d'inventé).
2. `docs/progress/board.md` et `docs/progress/reprise-tranche-1.md`.
3. `docs/progress/ecarts-tutoriel.md` — contexte du parcours à couvrir.
4. `docs/prompts/relais-tutoriel.md` (§ méthode).
5. `UNKNOWNS.md` — entrées **U015*** et **U016***, qui sont l'objet de ce lot.
6. Le code existant : `crates/reborn-core/src/audio.rs` (règles d'état audio
   déterministes, **aucune lecture de son**), `crates/reborn-app/src/loading/`
   (panneaux du parcours), et les notes `research/79-hud-habitat.md`,
   `research/85-effets.md`, `research/91-camera.md`.

## Périmètre exact

Le parcours du tutoriel est aujourd'hui **muet** et les panneaux s'ouvrent
d'un coup. Deux inconnues du registre couvrent ce manque :

| ID | Question à lever | Ce qui est attendu |
|---|---|---|
| **U015** | Durées, glissements et **sons** des ouvertures/fermetures de panneaux. Les valeurs « D2 » provisoires ont été **retirées** : aucune durée inventée n'est acceptable. | Décoder, pour les panneaux du parcours (P55, menu, P0, P19, P6, consigne), la durée exacte, la courbe ou le type de glissement, et le son déclenché. Implémenter la **règle déterministe** côté `reborn-core`, avec le temps injecté. |
| **U016** | **Déclencheurs exacts** des sons d'interface : boutons, achats, panneaux. | Décoder quels événements déclenchent quel son (banques XML + appels du binaire), et produire les **commandes de lecture** correspondantes via `reborn-core/src/audio.rs`. |

Ce lot est **décodage + règles**, pas restitution sonore. N'ajoute aucun
backend audio et ne lis aucun fichier de son.

Le **câblage côté client** (faire glisser réellement un panneau) se fait dans
`crates/reborn-app/src/loading/market.rs`, `village.rs`, `companion.rs`,
`hud.rs` — **ces fichiers appartiennent à d'autres agents en parallèle** :
tu ne les modifies pas. Décris le câblage attendu (fichier, fonction,
signature, comportement) dans `docs/progress/relais-sons-transitions.md`.

## Fichiers que tu as le droit d'écrire

- `crates/reborn-core/src/audio.rs`
- un nouveau fichier sous `crates/reborn-core/src/` si tu dois isoler les
  transitions (par exemple `transition.rs`), à déclarer dans `lib.rs`
- `research/102-sons-transitions.md` (numéro réservé pour toi)
- `docs/progress/relais-sons-transitions.md`

**Interdits** : tout `crates/reborn-app/src/loading/**`, `tools/**`,
`crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,shop}.rs`.

**Fichiers partagés réservés à l'intégrateur** — ne les modifie pas, décris
les changements souhaités dans ton fichier de progression :
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md`, `docs/progress/board.md`, `main.rs`.

## Méthode (règle d'or : on n'invente rien)

1. **Outil de lecture locale** :

   ```bash
   python3 tools/loupe.py  <export.txt>  --find 0x<constante>
   python3 tools/appels.py <dossier|fichier> 0x<adresse> --arg 2
   python3 tools/champs.py <dossier|fichier> 0x<offset> --ecritures --origines 2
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

3. **Ghidra en lecture seule**, seulement si le dump ne répond pas (adresse
   absente, décompilation en échec, appel indirect à vérifier). Le projet est
   verrouillé en exclusif : un seul processus à la fois, jamais de copie.

   ```bash
   /home/yatomi/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless \
     /home/yatomi/tmp/ghidra_proj_shop iav -process libiceage.so -noanalysis -readOnly \
     -scriptPath tools/ghidra -postScript DecompAt.java 0x<adresses...>
   ```

   Scripts : `Info.java`, `ListFns.java`, `DecompAt.java`, `DecompXrefs.java`,
   `FindStr.java`, `MemStr.java`, `MemVal.java`. Base d'image `0x100000`.
   Sorties **hors du dépôt** (`/tmp/...`).
4. **Les banques de sons de l'APK** sont dans le cache privé
   (`~/iav-cache/audio`, voir `research/` sur l'audio et
   `tools/audio_coverage.py`). Elles donnent les **déclencheurs** ; ne recopie
   aucun fichier ni nom de son dans le dépôt au-delà des identifiants
   nécessaires et déjà documentés.
4. **Pas de valeur par défaut.** Si une durée n'est pas retrouvée, la règle ne
   doit pas en inventer : laisse la transition absente et inscris la question
   dans `UNKNOWNS`. Un temps figé ou une constante « en attendant » est
   interdit (`AGENTS.md` règle d'or 2 et 3).
5. Consigne les preuves dans `research/102-sons-transitions.md` **avant** de
   coder.

## Livrables

1. Les règles déterministes (machine à états, `now_fn` injecté) + tests
   unitaires couvrant ouverture, fermeture, interruption et son manquant.
2. `research/102-sons-transitions.md` : adresses, tables, chaîne de preuve,
   limites.
3. `docs/progress/relais-sons-transitions.md` : résultat, commandes exactes,
   ce qui reste non vérifié, **câblage client attendu**, entrées `UNKNOWNS`
   proposées ou levées (mets à jour U015/U016 si tu les lèves : donne le texte
   exact pour l'intégrateur).
4. `./dev check` vert.
5. Commits **par responsabilité**. Termine par `git log --oneline main..HEAD`.
6. Ne pousse pas, ne fusionne pas, n'intègre pas : **c'est l'intégrateur qui
   fusionne**. Termine ta réponse par le **SHA complet** (`git rev-parse HEAD`)
   de ton dernier commit et la liste des chemins touchés.

Ne déclare rien « validé » : seul le propriétaire valide. Donne-lui la
commande exacte du jalon atteint.

**Commande de lancement du jeu** (à recopier dans ta réponse finale, avec ce que le propriétaire doit voir) :

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
