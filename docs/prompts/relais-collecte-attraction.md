# Consigne · lot `collecte-attraction` — le timer de récolte de l'attraction du début

Travaille en français. Lis `AGENTS.md`,
`docs/progress/problemes-2026-12-30.md` (points 23 et 26) et l'en-tête de
`crates/reborn-app/src/loading/village.rs` (la pastille `production`).

## Le retour du propriétaire (essai du 30 décembre)

> « L'**attraction** qu'il y a dans le village **dès le début** possède aussi son
> **timer de récolte** : il faut que ce soit **initialisé** et que l'on puisse la
> **récolter au bout d'un moment**, **avec la pastille**. »

## Ce qui est en place

- Les **animaux** (habitats) ont déjà une production : `residents.production_ms`,
  `production_remaining_ms`, la pastille « production prête » (lots 154→166,
  `badge_pose`, `BADGE_LABEL_HEIGHT`).
- Rien pour l'**attraction placée au départ** dans le village du tutoriel (celle
  qui est déjà là avant toute pose).

## Ce qu'il faut faire

1. **Identifier l'attraction du profil neuf** : le placement de `start.data` qui
  correspond (objet, position, modèle `21_001`) et vérifier qu'il est bien dans
  `Projection::objects`.
2. **Le timer** : quel champ porte le temps de production d'une attraction ?
   Cherche dans le binaire la structure d'un objet d'attraction (champs de
   production, de durée, d'état prêt) et la fonction qui l'incrémente — c'est le
   même mécanisme que les habitats (`0070f1f4` / `0070fd9c` / `0070d28c` pour la
   pastille), ou un autre. Donne l'adresse et les constantes.
3. **Initialisation** : au chargement du village, le timer doit être **initialisé**
   (départ de production) pour que la récolte soit possible au bout du délai.
4. **La récolte** : au bout du temps, la **pastille** apparaît au-dessus de
   l'attraction ; un clic dessus **récolte** (pièces/glands) et **relance** le
   timer. Cite la fonction de récolte et la table des gains.
5. **La hauteur de la pastille** : le propriétaire signale qu'elle est **trop
   basse** sur les animaux et les attractions (point 26). Le mécanisme
   `quest::marker_lift` / `badge_pose` existe : vérifie la hauteur relative à
   l'**attraction** et corrige si la source la donne.
6. Tests déterministes : timer initialisé au chargement ; pastille à l'échéance ;
   récolte → gain + timer relancé.

⚠️ Ne casse pas : les habitats et leur pastille, les oiseaux, la marche, la
caméra, le HUD, la boutique.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/235-collecte-attraction.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/resumes.py --query attraction | head -20
python3 tools/resumes.py --query récolte | head -20
grep -n "production_ms\|production_remaining_ms\|badge_pose" crates/reborn-app/src/loading/*.rs | head
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`, `hud.rs`,
`crates/reborn-core/src/breeding.rs` (si le calcul y vit, signale-le),
`research/235-collecte-attraction.md`,
`docs/progress/relais-collecte-attraction.md`.

**Interdits** : le reste (`quest.rs`, `intro.rs`, `walkers.rs`, `level_up.rs`,
`market.rs`, `companion.rs`, `birds.rs`, `ecran_demarrage.rs`, `loading.rs`,
`main.rs`, `crates/reborn-core/src/{tutorial,quests,village,anim,progression,shop,audio}.rs`,
`crates/reborn-render/**`, `crates/reborn-formats/**`, `crates/reborn-import/**`,
`tools/**`, `Cargo.toml`/`Cargo.lock`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `docs/prompts/**`).

## Livrables

`cargo test --locked -p reborn-app loading::` pendant le travail ;
**`./dev check`** une seule fois à la fin ; **ne pousse pas, ne fusionne pas**.
Termine par : SHA complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
