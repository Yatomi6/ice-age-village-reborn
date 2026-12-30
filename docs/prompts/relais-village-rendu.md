# Consigne agent · `village-rendu` (écarts V1, V2, V3, B4, H2)

Tu travailles dans le worktree `agent/village-rendu` du dépôt Rust
`ice-age-village-reborn`. Branche déjà créée : `agent/village-rendu`.
Tranche 1 encore **ouverte** après l'essai propriétaire du 30 décembre 2026.

Travaille **en français**. Lis, dans cet ordre, avant d'écrire une ligne :

**Commence par ton digest** (une page par écart, déjà établi + ce qui reste ouvert) : [V1-marcheurs](../evidence/V1-marcheurs.md), [V2-oiseaux](../evidence/V2-oiseaux.md), [V3-ocean](../evidence/V3-ocean.md), [B4-fond-boutique](../evidence/B4-fond-boutique.md), [H2-croix](../evidence/H2-croix.md).

**Aucune vérification visuelle n'est demandée** : tu n'as pas à capturer l'écran ni à comparer à l'original. Toutes tes valeurs viennent des fichiers de l'APK (binaire décompilé, tables, `.LANG`, assets). C'est **le propriétaire** qui juge le rendu à l'écran et signale ce qui ne va pas : ton rôle est de rendre chaque valeur traçable jusqu'à sa source.


1. `AGENTS.md` — règles absolues (aucun asset ni texte propriétaire dans Git,
   rien d'inventé).
2. `docs/progress/board.md`.
3. `docs/progress/reprise-tranche-1.md`.
4. `docs/progress/ecarts-tutoriel.md` — tes lignes : **V1, V2, V3, B4, H2**.
5. `docs/prompts/relais-tutoriel.md` — méthode générale.
6. Sources : `research/92-marcheurs.md`, `research/90-marche.md`,
   `research/90-ocean.md`, `research/91-couches.md`,
   `research/91-camera.md`, `research/91-raccords.md`,
   `research/81-marche-placement.md` (pour H2).

## Périmètre exact

Le **rendu du village** et ses interactions de pose, sur un profil neuf :

| ID | Résultat attendu | Premier contrôle technique |
|---|---|---|
| **V1** | Les **animaux marchent** dans le village. | Deux circuits : réactivation après `006cc708`, cases admissibles, chargement effectif de `46_007`. |
| **V2** | Les **oiseaux volent**. | Identifier le créateur, la mise à jour et la couche de dessin. Ne pas présumer qu'ils partagent le circuit V1. |
| **V3** | **Aucun océan** visible au zoom initial du tutoriel. | Comparer carte du profil neuf, caméra et couches pendant **tout** le zoom. Ne pas masquer l'eau globalement. |
| **B4** | Le fond derrière la boutique **diffère** du village seul. | Tracer les passes de dessin autour de P19 et leur ordre ; identifier la couche exacte. |
| **H2** | La **croix d'annulation est indisponible** pendant la pose guidée. | Vérifier séparément visibilité et zone cliquable, puis contrôler la **pose libre**. |

Les cinq points sont dans `crates/reborn-app/src/loading/village.rs` (et
`crates/reborn-core/src/anim.rs` pour l'animation). Ne traite **aucun**
autre écart : ils sont attribués à d'autres agents en parallèle
(M1–M2, B1–B3 + B5–B6, H1, P1–P3, suite du niveau 2).

⚠️ **Ne touche pas** `loading/market.rs` ni `coin_price.rs` : B4 se traite
côté **couches de dessin du village** (`village.rs`), pas dans le panneau
boutique. Si la correction exige malgré tout une modification de
`market.rs`, ne l'écris pas : décris-la précisément dans
`docs/progress/relais-village-rendu.md` pour l'intégrateur.

## Fichiers que tu as le droit d'écrire

- `crates/reborn-app/src/loading/village.rs`
- `crates/reborn-core/src/anim.rs`
- un nouveau fichier sous `crates/reborn-app/src/loading/` si tu dois isoler
  les marcheurs ou les oiseaux (préfixe `walkers` / `birds`)
- `research/96-village-rendu.md` (numéro réservé pour toi)
- `docs/progress/relais-village-rendu.md`

**Interdits** (un seul écrivain par chemin) : `loading/hud.rs`,
`loading/market.rs`, `loading/coin_price.rs`, `loading/companion.rs`,
`loading/intro.rs`, `crates/reborn-core/src/tutorial.rs`, `quests.rs`,
`village.rs`, `progression.rs`.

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
   (profil et journal dans `~/.local/state/reborn/agent/village-rendu/`).
   Si le cache a disparu, voir `docs/import.md` ; `~/iav-cache` existe aussi.
2. **Décompile avant de coder** — outils en lecture seule :

   ```bash
   python3 tools/loupe.py  <export.txt>  --find 0x<constante>
   python3 tools/appels.py <dossier|fichier> 0x<adresse> --arg 2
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
   `FindStr.java`, `NearFn.java`. Base d'image `0x100000`. Sorties **hors du
   dépôt** (`/tmp/...`).
3. **V3 — attention à la conclusion déjà écrite.** `research/90-ocean.md`
   établit que `ld_water` est une entrée de carte dessinée par un chemin
   décodé : une suppression ou un masquage global n'est **pas** sourcé.
   L'alignement exact à l'écran des bornes projetées du sprite pendant tout
   le zoom reste à établir. Ne code rien tant que ce n'est pas fait ; si la
   preuve manque, propose une entrée `UNKNOWNS` et avance sur V1/V2.
4. **V1/V2 — n'invente pas un circuit commun.** `research/92-marcheurs.md`
   décrit déjà les deux classes (Villager / QuestNPC). Vérifie la résolution
   effective du groupe `/46` par le chargeur **avant** de conclure qu'une
   ressource manque dans toutes les installations.
5. Vérifie les **états inverses** de chaque correction (pose guidée puis
   pose libre pour H2 ; eau présente hors tutoriel pour V3).
6. Si la preuve manque : **pas de code**, entrée `UNKNOWNS` proposée dans ton
   fichier de progression, et tu avances sur un autre point du lot.
7. Consigne les preuves dans `research/96-village-rendu.md` **avant** de coder.

## Livrables

1. Les correctifs dans le client, avec tests unitaires déterministes
   (ordre de dessin, admissibilité des cases, visibilité de la croix).
2. `research/96-village-rendu.md`.
3. `docs/progress/relais-village-rendu.md` : résultat par ID (V1, V2, V3,
   B4, H2), commandes exactes, ce qui reste non
   vérifié, entrées `UNKNOWNS` proposées, changements souhaités ailleurs.
4. `./dev check` vert. Lance aussi `xvfb-run -a ./dev smoke` si disponible.
5. Commits **par responsabilité** sur `agent/village-rendu`. Termine par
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
