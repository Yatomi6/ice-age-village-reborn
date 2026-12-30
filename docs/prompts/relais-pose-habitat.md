# Consigne agent · `pose-habitat` (écart H1)

Tu travailles dans le worktree `agent/pose-habitat` du dépôt Rust
`ice-age-village-reborn`. Branche déjà créée : `agent/pose-habitat`.
Tranche 1 encore **ouverte** après l'essai propriétaire du 30 décembre 2026.

Travaille **en français**. Lis, dans cet ordre, avant d'écrire une ligne :

**Aucune vérification visuelle n'est demandée** : tu n'as pas à capturer l'écran ni à comparer à l'original. Toutes tes valeurs viennent des fichiers de l'APK (binaire décompilé, tables, `.LANG`, assets). C'est **le propriétaire** qui juge le rendu à l'écran et signale ce qui ne va pas : ton rôle est de rendre chaque valeur traçable jusqu'à sa source.


1. `AGENTS.md` — règles absolues (aucun asset ni texte propriétaire dans Git,
   rien d'inventé).
2. `docs/progress/board.md`.
3. `docs/progress/reprise-tranche-1.md`.
4. `docs/progress/ecarts-tutoriel.md` — ta ligne : **H1**.
5. `docs/prompts/relais-tutoriel.md` — méthode générale.
6. Sources : `research/81-marche-placement.md`, `research/85-effets.md`,
   `research/80-tutoriel-habitat.md`, `research/86-consigne-animal.md`.

## Périmètre exact

Un seul écart, la **recherche de place** lors de la pose guidée de l'habitat :

| ID | Résultat attendu | Premier contrôle technique |
|---|---|---|
| **H1** | L'emplacement **proposé** pour l'habitat diffère de la proposition actuelle du client. | Rejouer l'occupation et l'**ordre de recherche** depuis le profil neuf (masque `0x801`, `0065d37c`, origine du tableau, conversion `0065bfd0`/`0065c000`). |

Cet écart vit dans `crates/reborn-core/src/village.rs` (calcul de la case
proposée). Tu es le **seul** agent à écrire dans le rendu du village côté
core ; en revanche `crates/reborn-app/src/loading/village.rs` est réservé à
un autre agent (`village-rendu`, écarts V1/V2/V3/B4/H2).

Ne traite **aucun** autre écart : ils sont attribués à d'autres agents en
parallèle (M1–M2, B1–B3 + B5–B6, V1–V3 + B4 + H2, P1–P3, suite du niveau 2).

## Fichiers que tu as le droit d'écrire

- `crates/reborn-core/src/village.rs`
- un nouveau fichier sous `crates/reborn-core/src/` si tu dois isoler la
  recherche de place (préfixe `placement`), à déclarer dans `lib.rs`
- `research/97-pose-habitat.md` (numéro réservé pour toi)
- `docs/progress/relais-pose-habitat.md`

**Interdits** (un seul écrivain par chemin) : `loading/village.rs`,
`loading/hud.rs`, `loading/market.rs`, `loading/coin_price.rs`,
`loading/companion.rs`, `loading/intro.rs`,
`crates/reborn-core/src/tutorial.rs`, `quests.rs`, `progression.rs`,
`anim.rs`.

Si l'affichage de la nouvelle case proposée demande une modification dans
`loading/village.rs`, **ne l'écris pas** : décris l'interface attendue
(fonction publique, entrées, sortie) dans `docs/progress/relais-pose-habitat.md`
pour que l'intégrateur la câble après fusion.

**Fichiers partagés réservés à l'intégrateur** — ne les modifie pas, décris
les changements souhaités dans ton fichier de progression :
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md`, `docs/progress/board.md`, `main.rs`.

## Méthode (règle d'or : on n'invente rien)

1. **Reproduis d'abord** :

   ```bash
   ./dev doctor
   REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
   ```

   Sur cette branche `agent/*`, `./dev` bascule seul sur `tools/agent.sh env`
   (profil et journal dans `~/.local/state/reborn/agent/pose-habitat/`).
   Si le cache a disparu, voir `docs/import.md` ; `~/iav-cache` existe aussi.
2. **Décompile avant de coder** — outils en lecture seule :

   ```bash
   python3 tools/loupe.py  <export.txt>  --find 0x801
   python3 tools/appels.py <dossier|fichier> 0x65d37c --arg 2
   python3 tools/champs.py <dossier|fichier> 0x<offset> --ecritures --origines 2
   ```

   Exports absents ? Régénère-les en lecture seule depuis le projet Ghidra
   privé (copie-le d'abord) :

   ```bash
   /home/yatomi/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless \
     /home/yatomi/tmp/ghidra_proj_shop iav -process libiceage.so -noanalysis -readOnly \
     -scriptPath tools/ghidra -postScript DecompAt.java 0x<adresses...>
   ```

   Scripts : `Info.java`, `ListFns.java`, `DecompAt.java`, `DecompXrefs.java`,
   `FindStr.java`. Base d'image `0x100000`. Sorties **hors du dépôt**.
3. **Un chemin statique ne prouve pas l'exécution.** Étant donné que
   `006c57b8`/`006cc798` peuvent être appelés par plusieurs entrées
   (`0050006c`, `005016a8`, `006c9af0`…), établis **le chemin réellement
   pris au démarrage du tutoriel** avant de figer l'ordre de recherche.
4. Reproduis l'occupation depuis un **profil neuf** : la proposition dépend
   des cases déjà occupées.
5. Si la preuve manque : **pas de code**, propose une entrée pour
   `UNKNOWNS.md` dans ton fichier de progression.
6. Consigne les preuves dans `research/97-pose-habitat.md` **avant** de coder.

## Livrables

1. Le correctif de la recherche de place côté core, avec tests unitaires
   déterministes (grille d'occupation, ordre de recherche, cas limite).
2. `research/97-pose-habitat.md` : adresses, branches, chaîne de preuve,
   limites.
3. `docs/progress/relais-pose-habitat.md` : résultat, commandes exactes,
   ce qui reste non
   vérifié, entrées `UNKNOWNS` proposées, interface attendue côté client.
4. `./dev check` vert.
5. Commits **par responsabilité** sur `agent/pose-habitat`. Termine par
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
