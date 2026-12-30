# Consigne agent · `boutique-refonte` (le HUD de la boutique P19 est faux)

Tu travailles dans le worktree `agent/boutique-refonte` du dépôt Rust
`ice-age-village-reborn`. Branche déjà créée : `agent/boutique-refonte`.
Tranche 1 encore **ouverte**.

Travaille **en français**. Lis, dans cet ordre, avant d'écrire une ligne :

**Commence par ton digest** (une page par écart, déjà établi + ce qui reste ouvert) : [B1-categories](../evidence/B1-categories.md), [B2-catalogue](../evidence/B2-catalogue.md), [B3-soldes](../evidence/B3-soldes.md), [B5-marqueur](../evidence/B5-marqueur.md), [B6-verso](../evidence/B6-verso.md).

1. `AGENTS.md` — règles absolues (aucun asset ni texte propriétaire dans Git,
   rien d'inventé).
2. `docs/progress/board.md`, `docs/progress/reprise-tranche-1.md`.
3. `docs/progress/ecarts-tutoriel.md` — tes lignes : **B1, B3, B5, B6**
   (B2 est laissé de côté, voir plus bas).
4. `docs/prompts/relais-tutoriel.md` (§ méthode).
5. `docs/progress/relais-boutique-cartes.md` — **le lot précédent**, et
   `research/95-boutique-cartes.md` sa note de source.
6. `research/92-boutique.md`, `research/89-carte.md`, `research/90-prix.md`,
   `research/88-p19.md`, `research/83-p19.md`, `research/84-suite-dialogue.md`
   (§ portefeuille).
7. `UNKNOWNS.md` — **U031, U032, U033** (ouvertes par ce lot) et **U017**
   (aucun repli quand une clé `.LANG` manque).

**Aucune vérification visuelle n'est demandée** : tu n'as pas à capturer
l'écran ni à comparer à l'original. Toutes tes valeurs viennent des fichiers
de l'APK (binaire décompilé, tables, `.LANG`, assets). C'est **le
propriétaire** qui juge le rendu à l'écran et signale ce qui ne va pas : ton
rôle est de rendre chaque valeur traçable jusqu'à sa source.

## Le point de départ : un travail déjà refusé

Le lot `boutique-cartes` est **fusionné dans `main`** et son résultat a été
**rejeté par le propriétaire** : *le HUD de la boutique est toujours faux*.
Ce qui a été livré :

- `crates/reborn-core/src/shop.rs` — liste active des catégories dérivée de
  `FUN_004cff30` et `FUN_0049437c` (ordre `8, 0, 1, 2, 10, 7` si offres
  présentes) ;
- `crates/reborn-app/src/loading/market.rs` — ces six libellés dessinés sur
  **les fiches texte `84` à `89` de `19_019`**, à la place du seul libellé de
  la fiche `173`.

Ce placement repose sur une **hypothèse non prouvée** : que les fiches `84..89`
sont bien les onglets de catégories. Elles ne portent, dans la note 95, qu'une
description de géométrie (`x = 30`, largeur `188`, hauteur `55`,
`y = 158, 247, 336, 425, 516, 603`, parent `95`) — rien n'établit que ce sont
les onglets, ni que six onglets sont affichés à cette étape.

## Ce que tu dois faire

**Reprends B1 depuis la source, sans défendre l'existant.** Le code livré est
suspect jusqu'à preuve du contraire : tu peux le corriger **ou le retirer**.

1. **Établis ce que sont réellement les fiches `84..89`** (et la fiche `173`) :
   à quel groupe elles appartiennent, qui les remplit, avec quelle clé `.LANG`,
   et si elles sont bien visibles à l'étape tutoriel. Si elles ne sont pas les
   onglets, **retire** le rendu actuel.
2. **Établis la vraie géométrie de la liste de catégories** : nombre, position,
   taille, ordre, libellés, frame de l'onglet sélectionné (la frame est écrite
   dans l'objet texte en `004944f8`–`00494504`, `w9` de `0049437c`) et le
   défilement au glissement.
3. **B3 — les soldes** : relier la barre supérieure (fiche `134` de `24_004`,
   fiches `135..137`, format `00730534`) au portefeuille du profil neuf
   (`0080834c` → `5000` et `20`). **Identifier les lecteurs de texte des
   montants** avant de dessiner quoi que ce soit. Ne déclenche **aucun achat** :
   la dépense se teste en test unitaire.
4. **B5 / B6** : condition et ancrage du point d'exclamation du bouton
   d'information (`004db4c0`), puis verso de la carte (`00646124 → 004db41c →
   004db4c0`, `005faecc`, `+fa8 → +fc0`).

⚠️ `005faf64` (29 132 octets, dessin des fiches) échoue à la décompilation
Ghidra et bloque B2, B5 et B6. **Change de méthode** plutôt que de réessayer :
Ghidra avec analyse complète sur une copie jetable, désassemblage brut
(`llvm-objdump -d --start-address/--stop-address` sur l'extrait de
`libiceage.so`), `NearFn.java`/`Info.java` pour encadrer la fonction, ou une
trace d'exécution si un outil de traçage est disponible. Si elle s'avère être
de la donnée ou un découpage ARM/Thumb fautif, dis-le avec la preuve.

**B2 (catalogue filtré et paginé) est hors périmètre** : ne l'ouvre pas tant
que `005faf64` n'est pas lisible.

## Fichiers que tu as le droit d'écrire

- `crates/reborn-app/src/loading/market.rs`
- `crates/reborn-app/src/loading/coin_price.rs`
- `crates/reborn-core/src/shop.rs`
- `research/103-boutique-refonte.md` (numéro réservé pour toi)
- `docs/progress/relais-boutique-refonte.md`

**Interdits** (un seul écrivain par chemin) : `loading/hud.rs`,
`loading/village.rs`, `loading/companion.rs`, `loading/intro.rs`,
`crates/reborn-core/src/tutorial.rs`, `quests.rs`, `village.rs`, `anim.rs`,
`progression.rs`, `breeding.rs`, `audio.rs`, `tools/**`.

**Fichiers partagés réservés à l'intégrateur** — ne les modifie pas, décris
les changements souhaités dans ton fichier de progression :
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md`, `docs/progress/board.md`, `main.rs`.

## Méthode (règle d'or : on n'invente rien)

1. **Reproduis le parcours** :

   ```bash
   ./dev doctor
   REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
   ```

   Sur cette branche `agent/*`, `./dev` bascule seul sur `tools/agent.sh env`
   (profil et journal dans `~/.local/state/reborn/agent/boutique-refonte/`).
   Si le cache a disparu, voir `docs/import.md` ; `~/iav-cache` existe aussi.
2. **Outils de lecture locale** :

   ```bash
   python3 tools/loupe.py  <export.txt>  --find 0x<constante>
   python3 tools/appels.py <dossier|fichier> 0x<adresse> --arg 2
   python3 tools/champs.py <dossier|fichier> 0x<offset> --ecritures --origines 2
   ```
3. **Ghidra en lecture seule** directement sur le projet partagé (jamais de copie) :

   ```bash
   /home/yatomi/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless \
     /home/yatomi/tmp/ghidra_proj_shop iav -process libiceage.so -noanalysis -readOnly \
     -scriptPath tools/ghidra -postScript DecompAt.java 0x<adresses...>
   ```

   Scripts : `Info.java`, `ListFns.java`, `DecompAt.java`, `DecompXrefs.java`,
   `FindStr.java`, `NearFn.java`, `MemVal.java`, `MemStr.java`,
   `DecompNew.java`. Base d'image `0x100000`. Sorties **hors du dépôt**.
4. ⚠️ **Vérifie la variante du binaire** : une version modifiée du jeu change
   les ressources à la dépense.
5. **Un chemin statique ne prouve pas l'exécution.** Vérifie les branches sur
   un profil neuf.
6. Si la preuve manque : **pas de code**, entrée `UNKNOWNS` proposée dans ton
   fichier de progression. **Ne conserve pas** un rendu dont la source n'est
   pas établie : mieux vaut retirer une ligne non prouvée que la garder.
7. Consigne les preuves dans `research/103-boutique-refonte.md` **avant** de
   coder.

## Livrables

1. Le code corrigé (ou retiré) — chaque valeur du HUD tracée jusqu'à sa source.
2. `research/103-boutique-refonte.md`.
3. `docs/progress/relais-boutique-refonte.md` : pour chaque écart (B1, B3, B5,
   B6) l'état, ce qui a été **retiré** et pourquoi, les commandes exactes
   lancées, ce qui reste non vérifié, les entrées `UNKNOWNS` proposées ou
   levées (texte exact pour l'intégrateur).
4. `./dev check` vert.
5. Commits **par responsabilité**. Termine par `git log --oneline main..HEAD`.
6. Ne pousse pas, ne fusionne pas, n'intègre pas : **c'est l'intégrateur qui
   fusionne**. Termine ta réponse par le **SHA complet** (`git rev-parse HEAD`)
   de ton dernier commit et la liste des chemins touchés.

Ne déclare rien « validé » : seul le propriétaire valide.

**Commande de lancement du jeu** (à recopier dans ta réponse finale, avec ce que le propriétaire doit voir) :

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
