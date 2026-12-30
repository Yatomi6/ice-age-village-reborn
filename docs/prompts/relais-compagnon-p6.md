# Consigne agent · `compagnon-p6` (écarts P1, P2, P3)

Tu travailles dans le worktree `agent/compagnon-p6` du dépôt Rust
`ice-age-village-reborn`. Branche déjà créée : `agent/compagnon-p6`.
Tranche 1 encore **ouverte** après l'essai propriétaire du 30 décembre 2026.

Travaille **en français**. Lis, dans cet ordre, avant d'écrire une ligne :

**Commence par ton digest** (une page par écart, déjà établi + ce qui reste ouvert) : [P1-vignette](../evidence/P1-vignette.md), [P2-rendement](../evidence/P2-rendement.md), [P3-temps](../evidence/P3-temps.md).

**Aucune vérification visuelle n'est demandée** : tu n'as pas à capturer l'écran ni à comparer à l'original. Toutes tes valeurs viennent des fichiers de l'APK (binaire décompilé, tables, `.LANG`, assets). C'est **le propriétaire** qui juge le rendu à l'écran et signale ce qui ne va pas : ton rôle est de rendre chaque valeur traçable jusqu'à sa source.


1. `AGENTS.md` — règles absolues (aucun asset ni texte propriétaire dans Git,
   rien d'inventé).
2. `docs/progress/board.md`.
3. `docs/progress/reprise-tranche-1.md`.
4. `docs/progress/ecarts-tutoriel.md` — tes lignes : **P1, P2, P3**.
5. `docs/prompts/relais-tutoriel.md` — méthode générale.
6. Sources : `research/88-p6.md`, `research/87-selection-compagnon.md`,
   `research/86-consigne-animal.md`, `research/90-prix.md`.

## Périmètre exact

Le panneau **P6**, la recherche d'un compagnon, sur un profil neuf :

| ID | Résultat attendu | Premier contrôle technique |
|---|---|---|
| **P1** | Le panneau de recherche affiche la **vignette de l'animal**. | Résoudre le modèle et la frame dans le contexte de la sélection. |
| **P2** | Le **rendement** de l'habitat est affiché. | Suivre le calcul, l'unité et le format localisé, du modèle vers P6. |
| **P3** | Le **temps de production** est affiché. | Identifier l'origine du temps, le format et la **fréquence de mise à jour** de P6. |

Les trois points sont dans `crates/reborn-app/src/loading/companion.rs` (et
`coin_price.rs` seulement si le formatage localisé doit y être partagé — dans
ce cas **ne modifie pas** `coin_price.rs`, il appartient à un autre agent :
duplique ce qu'il faut dans `companion.rs` et signale la factorisation
souhaitée à l'intégrateur).

Ne traite **aucun** autre écart : ils sont attribués à d'autres agents en
parallèle (M1–M2, B1–B3 + B5–B6, V1–V3 + B4 + H2, H1, suite du niveau 2).

## Fichiers que tu as le droit d'écrire

- `crates/reborn-app/src/loading/companion.rs`
- un nouveau fichier sous `crates/reborn-app/src/loading/` si tu dois isoler
  le rendu de P6 (préfixe `p6`), à déclarer dans `loading/mod.rs`
- `crates/reborn-core/src/breeding.rs` (si le rendement ou le temps doivent
  être calculés côté core — personne d'autre n'y touche)
- `research/98-compagnon-p6.md` (numéro réservé pour toi)
- `docs/progress/relais-compagnon-p6.md`

**Interdits** (un seul écrivain par chemin) : `loading/hud.rs`,
`loading/village.rs`, `loading/market.rs`, `loading/coin_price.rs`,
`loading/intro.rs`, `crates/reborn-core/src/tutorial.rs`, `quests.rs`,
`village.rs`, `anim.rs`, `progression.rs`.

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
   (profil et journal dans `~/.local/state/reborn/agent/compagnon-p6/`).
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
   `FindStr.java`. Base d'image `0x100000`. Sorties **hors du dépôt**.
3. **P2 / P3 — l'unité et le format comptent.** Vérifie l'unité réellement
   employée côté binaire (secondes, millisecondes, minutes) et la clé `.LANG`
   du libellé. **Aucun repli anglais ni texte inventé** si la clé manque :
   voir `UNKNOWNS` U017.
4. **P3 — la fréquence de mise à jour** fait partie du résultat : un temps
   figé au moment de l'ouverture n'est pas conforme. Vérifie comment
   l'original rafraîchit P6, et teste les deux états (compagnon sélectionné,
   puis autre sélection).
5. Si la preuve manque : **pas de code**, propose une entrée `UNKNOWNS` dans
   ton fichier de progression, et avance sur un point indépendant du lot.
6. Consigne les preuves dans `research/98-compagnon-p6.md` **avant** de coder.

## Livrables

1. Les correctifs dans le client, avec tests unitaires déterministes
   (calcul de rendement, formatage du temps avec `now_fn` injecté).
2. `research/98-compagnon-p6.md`.
3. `docs/progress/relais-compagnon-p6.md` : résultat par ID (P1, P2, P3),
   commandes exactes, ce qui reste non vérifié,
   entrées `UNKNOWNS` proposées.
4. `./dev check` vert.
5. Commits **par responsabilité** sur `agent/compagnon-p6`. Termine par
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
