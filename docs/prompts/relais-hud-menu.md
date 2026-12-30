# Consigne agent · `hud-menu` (écarts M1 et M2)

Tu travailles dans le worktree `agent/hud-menu` du dépôt Rust
`ice-age-village-reborn`. Branche déjà créée : `agent/hud-menu`.
Tranche 1 encore **ouverte** après l'essai propriétaire du 30 décembre 2026.

Travaille **en français**. Lis, dans cet ordre, avant d'écrire une ligne :

**Aucune vérification visuelle n'est demandée** : tu n'as pas à capturer l'écran ni à comparer à l'original. Toutes tes valeurs viennent des fichiers de l'APK (binaire décompilé, tables, `.LANG`, assets). C'est **le propriétaire** qui juge le rendu à l'écran et signale ce qui ne va pas : ton rôle est de rendre chaque valeur traçable jusqu'à sa source.


1. `AGENTS.md` — règles absolues (aucun asset ni texte propriétaire dans Git,
   rien d'inventé).
2. `docs/progress/board.md` — l'état des tranches.
3. `docs/progress/reprise-tranche-1.md` — où reprendre.
4. `docs/progress/ecarts-tutoriel.md` — les 16 écarts (tes lignes : **M1, M2**).
5. `docs/prompts/relais-tutoriel.md` — la méthode générale de relais.
6. Sources : `research/79-hud-habitat.md` puis
   `research/93-tiroir-tutoriel.md` (§ tiroir du tutoriel et branche `004954b4`).

## Périmètre exact

Deux écarts seulement, ceux du menu et de la nurserie sur un **profil neuf** :

| ID | Résultat attendu sur le parcours neuf | Premier contrôle technique |
|---|---|---|
| **M1** | *Amis* affiche un **cadenas** au départ. | Remonter au critère de déverrouillage du bouton ; vérifier **aussi** l'état débloqué (les deux états). |
| **M2** | La **nurserie vide** n'affiche **aucun œuf**. | Distinguer l'icône du bouton et l'indicateur conditionnel ; vérifier **vide puis occupée**. |

Ces deux points sont du même écran (`crates/reborn-app/src/loading/hud.rs`).
Ne traite **aucun** autre écart du relevé : ils sont attribués à d'autres
agents en parallèle (B1–B6, V1–V3, H1–H2, P1–P3, suite du niveau 2).

## Fichiers que tu as le droit d'écrire

- `crates/reborn-app/src/loading/hud.rs`
- un nouveau fichier sous `crates/reborn-app/src/loading/` si tu dois isoler
  un panneau (préfixe `nursery`), à déclarer dans `loading/mod.rs`
- `crates/reborn-core/src/progression.rs` (si l'état de déverrouillage doit
  y être exposé)
- `research/94-hud-menu.md` (notes de preuve, numéro réservé pour toi)
- `docs/progress/relais-hud-menu.md` (résultat, commandes, limites)

**Interdits** (d'autres agents y travaillent en même temps, un seul écrivain
par chemin) : `loading/village.rs`, `loading/market.rs`, `loading/coin_price.rs`,
`loading/companion.rs`, `loading/intro.rs`, `crates/reborn-core/src/tutorial.rs`,
`crates/reborn-core/src/quests.rs`, `crates/reborn-core/src/village.rs`,
`crates/reborn-core/src/anim.rs`.

**Fichiers partagés réservés à l'intégrateur** — ne les modifie pas, décris
les changements souhaités dans `docs/progress/relais-hud-menu.md` :
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md`, `docs/progress/board.md`, `main.rs`.

## Méthode (règle d'or : on n'invente rien)

1. **Reproduis d'abord.** Le diagnostic tourne avec un cache local privé
   en lecture seule (aucun fichier de jeu dans Git) :

   ```bash
   ./dev doctor
   REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
   ```

   Sur cette branche `agent/*`, `./dev` bascule seul sur `tools/agent.sh env`
   (profil et journal dans `~/.local/state/reborn/agent/hud-menu/`). Si le
   cache `/var/tmp/...` a disparu, voir `docs/import.md` et utilise
   `~/iav-cache`.
2. **Décompile avant de coder.** Depuis le dessin (`hud.rs`) remonte à
   l'appelant et aux écritures d'état. Outils en lecture seule, sans relancer
   Ghidra pour une simple recherche :

   ```bash
   python3 tools/loupe.py  <export.txt>  --find 0x<constante>
   python3 tools/appels.py <dossier|fichier> 0x<adresse> --arg 2
   python3 tools/champs.py <dossier|fichier> 0x<offset> --ecritures --origines 2
   ```

   Les exports décompilés ne sont pas présents en permanence sur la machine.
   Si le dossier d'exports manque, régénère-les en **lecture seule** depuis le
   projet Ghidra privé (copie-le avant toute écriture) :

   ```bash
   /home/yatomi/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless \
     /home/yatomi/tmp/ghidra_proj_shop iav -process libiceage.so -noanalysis -readOnly \
     -scriptPath tools/ghidra -postScript DecompAt.java 0x<adresses...>
   ```

   Scripts utiles dans `tools/ghidra/` : `Info.java`, `ListFns.java`,
   `DecompAt.java`, `DecompXrefs.java`, `FindStr.java`. Base d'image
   `0x100000`. Garde toutes les sorties **hors du dépôt** (`/tmp/...`).
3. Vérifie **la variante du binaire** : une version modifiée du jeu change
   les ressources à la dépense. Ne conclus jamais depuis un état modifié.
4. Vérifie les **deux états** de chaque condition (cadenas affiché / retiré,
   œuf absent / présent).
5. Si la preuve manque : **pas de code**, propose une entrée pour
   `UNKNOWNS.md` (donne-la dans ton fichier de progression, l'intégrateur
   l'ajoutera) et avance sur l'autre point.
6. Consigne les preuves dans `research/94-hud-menu.md` **avant** de coder.

## Livrables

1. Le correctif dans le client, avec tests unitaires déterministes.
2. `research/94-hud-menu.md` : adresses, branches, chaîne de preuve, limites.
3. `docs/progress/relais-hud-menu.md` : résultat, commandes exactes lancées,
   ce qui reste non vérifié, entrées
   `UNKNOWNS` proposées, changements souhaités sur les fichiers partagés.
4. `./dev check` vert (build, tests, Clippy, garde Git, liens, tests Python).
5. Commits **par responsabilité** sur `agent/hud-menu` : preuve de recherche
   d'un côté, correctif et tests de l'autre. Termine par
   le diff résumé (`git log --oneline main..HEAD`).
6. Ne pousse pas, ne fusionne pas, n'intègre pas : **c'est l'intégrateur qui
   fusionne**. Termine ta réponse par le **SHA complet** (`git rev-parse HEAD`)
   de ton dernier commit et la liste des chemins touchés.

Ne déclare rien « validé » : seul le propriétaire valide, sur comparaison
privée. Donne-lui la commande exacte du jalon atteint.

**Commande de lancement du jeu** (à recopier dans ta réponse finale, avec ce que le propriétaire doit voir) :

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
