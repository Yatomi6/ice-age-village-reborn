# Consigne agent · `boutique-cartes` (écarts B1, B2, B3, B5, B6)

Tu travailles dans le worktree `agent/boutique-cartes` du dépôt Rust
`ice-age-village-reborn`. Branche déjà créée : `agent/boutique-cartes`.
Tranche 1 encore **ouverte** après l'essai propriétaire du 30 décembre 2026.

Travaille **en français**. Lis, dans cet ordre, avant d'écrire une ligne :

**Aucune vérification visuelle n'est demandée** : tu n'as pas à capturer l'écran ni à comparer à l'original. Toutes tes valeurs viennent des fichiers de l'APK (binaire décompilé, tables, `.LANG`, assets). C'est **le propriétaire** qui juge le rendu à l'écran et signale ce qui ne va pas : ton rôle est de rendre chaque valeur traçable jusqu'à sa source.


1. `AGENTS.md` — règles absolues (aucun asset ni texte propriétaire dans Git,
   rien d'inventé).
2. `docs/progress/board.md`.
3. `docs/progress/reprise-tranche-1.md`.
4. `docs/progress/ecarts-tutoriel.md` — tes lignes : **B1, B2, B3, B5, B6**.
5. `docs/prompts/relais-tutoriel.md` — méthode générale.
6. Sources : `research/92-boutique.md`, `research/83-p19.md`,
   `research/89-carte.md`, `research/90-prix.md`, `research/88-p19.md`,
   `research/84-suite-dialogue.md` (§ portefeuille des soldes).

## Périmètre exact

Le parcours **boutique P19** vu à l'écran, sur un profil neuf :

| ID | Résultat attendu | Premier contrôle technique |
|---|---|---|
| **B1** | **Toutes** les sections présentes à cette étape sont visibles : nouveautés, animaux, divertissements… | Résoudre la liste active, son ordre, les libellés et les états de sélection. |
| **B2** | Le catalogue affiche **tous** les animaux attendus au tutoriel. | Filtrage et tri par `006aea64` et `006afecc` ; vérifier pagination et emplacements. |
| **B3** | Les **soldes réels** figurent dans la barre supérieure. | Relier la barre au portefeuille **avant et après dépense** ; écarter les effets d'une version modifiée. |
| **B5** | Un **point d'exclamation** surmonte le bouton d'information du paresseux. | Décoder la condition et l'ancrage du marqueur sur la carte. |
| **B6** | Le bouton d'information **retourne chaque carte** et présente les statistiques de l'animal correspondant. | Suivre le rappel du bouton, le changement de face, les champs et le retour ; tester plusieurs cartes **sans achat**. |

Ces cinq points sont dans `crates/reborn-app/src/loading/market.rs` et
`coin_price.rs`. Ne traite **aucun** autre écart : ils sont attribués à
d'autres agents en parallèle (M1–M2, V1–V3, H1–H2, P1–P3, suite du niveau 2).

## Fichiers que tu as le droit d'écrire

- `crates/reborn-app/src/loading/market.rs`
- `crates/reborn-app/src/loading/coin_price.rs`
- `research/95-boutique-cartes.md` (numéro réservé pour toi)
- `docs/progress/relais-boutique-cartes.md`

**Interdits** (un seul écrivain par chemin) : `loading/hud.rs`,
`loading/village.rs`, `loading/companion.rs`, `loading/intro.rs`,
`crates/reborn-core/src/tutorial.rs`, `quests.rs`, `village.rs`,
`anim.rs`, `progression.rs`.

Si un calcul doit vivre dans `reborn-core` (`game.rs` est libre, ou un
nouveau fichier `core/shop.rs`), tu peux les écrire : personne d'autre n'y
touche. Signale-le dans ton fichier de progression.

**Fichiers partagés réservés à l'intégrateur** — ne les modifie pas, décris
les changements souhaités dans `docs/progress/relais-boutique-cartes.md` :
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md`, `docs/progress/board.md`, `main.rs`.

## Méthode (règle d'or : on n'invente rien)

1. **Reproduis d'abord** :

   ```bash
   ./dev doctor
   REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
   ```

   Sur cette branche `agent/*`, `./dev` bascule seul sur `tools/agent.sh env`
   (profil et journal dans `~/.local/state/reborn/agent/boutique-cartes/`).
   Si le cache a disparu, voir `docs/import.md` ; `~/iav-cache` existe aussi.
2. **Décompile avant de coder** — outils en lecture seule :

   ```bash
   python3 tools/loupe.py  <export.txt>  --find 0x<constante>
   python3 tools/appels.py <dossier|fichier> 0x<adresse> --arg 2
   python3 tools/champs.py <dossier|fichier> 0x<offset> --ecritures --origines 2
   ```

   Les exports ne sont pas toujours présents. Sinon, régénère-les en lecture
   seule depuis le projet Ghidra privé (copie-le d'abord) :

   ```bash
   /home/yatomi/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless \
     /home/yatomi/tmp/ghidra_proj_shop iav -process libiceage.so -noanalysis -readOnly \
     -scriptPath tools/ghidra -postScript DecompAt.java 0x<adresses...>
   ```

   Scripts : `Info.java`, `ListFns.java`, `DecompAt.java`, `DecompXrefs.java`,
   `FindStr.java`. Base d'image `0x100000`. Sorties **hors du dépôt**.
3. ⚠️ **B3 et les soldes : vérifie la variante du binaire.** Une version
   modifiée du jeu change les ressources à la dépense ; ne conclus jamais
   depuis un état modifié. Le portefeuille du profil neuf est initialisé à
   `0080834c` (voir `research/82-file-habitat-animal.md`) : repars de là.
4. **B6 : ne déclenche aucun achat.** Teste le retour de carte sur plusieurs
   animaux différents, puis le retour à l'état initial.
5. Si la preuve manque : **pas de code**, propose une entrée pour
   `UNKNOWNS.md` dans ton fichier de progression, et avance sur un point
   indépendant du lot.
6. Consigne les preuves dans `research/95-boutique-cartes.md` **avant** de
   coder.

## Livrables

1. Les correctifs dans le client, avec tests unitaires déterministes
   (filtrage, tri, pagination, formatage localisé des soldes).
2. `research/95-boutique-cartes.md`.
3. `docs/progress/relais-boutique-cartes.md` : résultat par ID (B1…B6),
   commandes exactes, ce qui reste non
   vérifié, entrées `UNKNOWNS` proposées.
4. `./dev check` vert.
5. Commits **par responsabilité** sur `agent/boutique-cartes`. Termine par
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
