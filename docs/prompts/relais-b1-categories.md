# Consigne · lot `b1-categories` — B1, la liste des sections de la boutique P19

Worktree `agent/b1-categories`. Tranche 1 ouverte. **Un seul écart.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
[le digest B1](../evidence/B1-categories.md) (commence par lui), puis
`docs/progress/relais-boutique-refonte.md` et `research/103-boutique-refonte.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire

> « L'interface d'habitat, d'attraction, de décoration… **n'affiche pas bien
> tout**. »

Concrètement : dans P19, **seule la catégorie courante est dessinée** (fiche
`173`, `00561270` → `005a1b2c`). Les autres sections (Nouveautés, Animaux,
Attractions, Décorations, Amis, Spécial…) n'apparaissent pas.

⚠️ Un lot précédent avait dessiné six libellés sur les fiches `84..89` de
`19_019` : **le propriétaire a jugé le résultat faux et le code a été retiré.**
Ne refais pas cette supposition — établis d'abord **ce que sont ces fiches**.

## La question, en trois temps

1. **Le lecteur des catégories inactives** : quelle fonction dessine les
   onglets ? `004cff30` donne la liste active (`UI+0x10b0`) et `0049437c`
   associe une frame par catégorie (`UI+0x11f20`, `UI+0x9bc..`), mais **rien
   n'établit encore qui les dessine tous**.
2. **Le rôle des fiches `84..89`** de `19_019` (type 7, `x=30`, `l=188`,
   `h=55`, `y=158,247,336,425,516,603`, parent 95) — et leur lien avec la
   fiche `173`.
3. **L'état sélectionné** (frame `w9` écrite en `004944f8`–`00494504`) et le
   défilement au glissement.

## Outils (avant Ghidra)

```bash
python3 tools/cases.py --addr 0x4cff30 --show --lines 60
python3 tools/cases.py --called-by 0x4cff30
python3 tools/cases.py --dossier 0x84                # qui manipule l'indice 132
python3 tools/correspondance.py --lookup 0x4cff30
python3 tools/resumes.py --query catégorie
```

Le dump des 20 233 fonctions est dans `~/tmp/reborn-exports/all.txt`.
Ghidra seulement s'il ne répond pas : voir les commandes exactes dans
`AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
Attention : `005faf64` (dessin des fiches) échouait à cause du plafond de
charge utile ; les scripts du dépôt le règlent maintenant.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/market.rs`,
`crates/reborn-core/src/shop.rs`,
`research/109-b1-categories.md`, `docs/progress/relais-b1-categories.md`.

**Interdits** : `loading/hud.rs`, `village.rs`, `coin_price.rs`,
`companion.rs`, `intro.rs`, `crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

**Règle d'or** : une valeur sans source = pas de code + entrée `UNKNOWNS`.
Mieux vaut retirer une ligne non prouvée que la garder.

Correctif + tests, note `research/109-b1-categories.md`, fichier de progression
(résultat, commandes, ce qui reste non vérifié, inconnues proposées).
Commits par responsabilité. **Ne pousse pas, ne fusionne pas** : termine par le
**SHA complet** (`git rev-parse HEAD`), le résultat de `./dev check` et
`git log --oneline main..HEAD`.

**Commande de lancement du jeu** (à recopier dans ta réponse finale, avec ce que le propriétaire doit voir) :

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
