# Consigne · lot `levelup-etoiles-4` — mesurer l'original, pas relire le binaire

Worktree `agent/levelup-etoiles-4`, créé sur `main` = `fd1baf1`. Tranche 1
ouverte. **Un seul écran : la montée de niveau (panneau `0xb`).**

Travaille en français. Lis `AGENTS.md`, `docs/progress/relais-levelup-etoiles-3.md`
(60 lignes, lot intégré) et **rien d'autre au départ**. Ne relis ni 155, ni 162,
ni 167 en entier : ce relais les résume.

## Le retour du propriétaire (essai du 30 décembre, après `7f9e158`)

> « **c'est toujours très mauvais, rien n'a changé** »

Exact : les lots 162, 167 **et** ceux d'avant ont livré des tests et des notes,
**zéro pixel**. Trois tours de lecture du binaire ont conclu « la source ne
donne pas plus ». **Change de méthode : mesure d'abord l'original.**

## Étape 1 (prioritaire) — trouver une capture de la montée de niveau

`/home/yatomi/code/perso/ice-age-village-reborn/screenshots/` : **28 PNG de
l'original, hors dépôt** (jamais copiés ni cités comme fichiers versionnés).
Repère par script celle où le panneau `0xb` est ouvert. Signature de couleurs
relevée dans le cache (à confirmer sur l'image) :

- intérieur du panneau : crème **(229, 220, 190)**, bordure noire ;
- mot `LEVEL` et chiffres : orange **(235, 178, 89)** ;
- étoiles bleues si présentes : **(65, 162, 223)** et **(114, 191, 245)**.

Un script de masques suffit (une vingtaine de lignes de Python, hors dépôt).
**Écris le nom du fichier retenu dans ta note dans les 10 premières minutes.**

## Étape 2 — mesurer, si une capture existe

Ramène tout au canevas **960 × 600** (comme `research/163` §5.1, précision
± n px) et donne un tableau :

| Grandeur | Mesuré | Notre modèle |
|---|---|---|
| boîte du panneau (`x0,y0,x1,y1`) | | `783 × 591`, marges 24 / 25 px |
| part de l'écran couverte (largeur, hauteur) | | 81,56 % × 92,34 % |
| boîte du mot `LEVEL` | | (à lire dans `level.rs`) |
| boîte des chiffres | | |
| planche, bouton CONTINUE | | |
| étincelles : combien, où | | 11 fiches `24_001` |
| **élément bleu** : combien, où, taille | | **aucun** dans notre modèle |

**Si l'une de ces lignes diffère, c'est le modèle qui est faux** : la capture
est une mesure de l'original, elle prime sur la lecture du code. Corrige la
valeur concernée (avec sa provenance « mesure, ± n px ») et un test
déterministe qui la porte.

## Étape 3 — s'il n'y a aucune capture de cet écran

Dis-le en une ligne, puis fais le seul travail encore utile : **le tableau de ce
que notre client peint réellement** pour `0xb` (fiche par fiche : index,
planche, frame, rectangle sur le canevas), confronté aux 74 fiches de
`19_011`. Sors les 3 écarts les plus visibles (ordre, ancre, échelle, fiche
jamais peinte, texte trop petit…). Ne code rien sans source : liste-les.

## Budget de contexte — règles absolues

1. **Chaque commande est bornée** : `| head -40`, `--lines 40`, `grep -m 5`.
   Jamais plus de 40 lignes de sortie.
2. **Jamais** le corps d'une fonction décompilée en entier ; 40 lignes de la
   zone utile, ou 40 instructions de désassemblage par tranche.
3. **Délègue toute exploration longue** à un `subagent` (`scout`, lecture
   seule) : question précise, réponse exigée en **10 lignes maximum**.
4. **Écris après chaque constat** : 5 lignes dans
   `research/171-levelup-etoiles-4.md` puis `git commit`. Jamais plus de
   3 étapes sans commit.
5. **À la moitié de ta fenêtre** (ou après 15 échanges) : arrête, écris,
   commite, rends le relais avec ce qui est acquis.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/level_up.rs` ;
- un **nouveau** `research/171-levelup-etoiles-4.md` (162, 167 pris) ;
- `docs/progress/relais-levelup-etoiles-4.md`.

**Interdits** : le reste de `crates/reborn-app/src/`, `crates/reborn-core/**`,
`crates/reborn-render/**`, `crates/reborn-formats/**`, `crates/reborn-import/**`,
`tools/**`, `Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`,
`AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`, `main.rs`.

## Livrables

1. Le tableau de mesure (ou la phrase « aucune capture »).
2. Le correctif correspondant + tests déterministes ;
   `cargo test --locked -p reborn-app level_up` pendant le travail.
3. Note `research/171-levelup-etoiles-4.md` + `docs/progress/relais-levelup-etoiles-4.md`.
4. **`./dev check`** une seule fois, à la fin.
5. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
