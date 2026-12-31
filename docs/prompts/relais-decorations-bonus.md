# Consigne · lot `decorations-bonus` — le bonus en pourcentage des décorations

Travaille en français. Lis `AGENTS.md` et le point **24** de
`docs/progress/problemes-2026-12-30.md`.

## Le retour du propriétaire (essai du 30 décembre)

> « Les **décorations** censées **booster en pourcentage** les attractions et
> animaux ne donnent pas de pourcentage — ou en tout cas, je ne vois pas leur
> répercussion sur les **rendements des paresseux**. »

## Ce qu'il faut établir, dans l'ordre

1. **Le bonus existe-t-il dans la source ?** Cherche dans le binaire la
   mécanique de bonus des décorations : un champ de pourcentage sur l'objet
   (modèle `21_001` / table des éléments), une fonction qui applique le bonus au
   **rendement** d'un habitat ou d'une attraction. Donne l'adresse et les
   constantes.
2. **Où le pourcentage est affiché** : quelle fiche/quel texte de l'interface
   porte le « +X % » (P6 ? panneau de l'habitat ? liste des décorations ?) et
   quelle clé `.LANG` / quel gabarit.
3. **L'effet sur le rendement** : dans le calcul de production
   (`crates/reborn-core/src/breeding.rs`, `production_remaining_ms`,
   `yield`), le bonus est-il appliqué aujourd'hui ? S'il ne l'est pas, corrige
   **avec la formule sourcée** (base × (1 + somme des bonus ?) — cite la
   fonction).
4. **Vérification** : un test déterministe qui compare le rendement sans
   décoration et avec (valeur sourcée), et l'affichage du pourcentage.

## Capturer ton écran (pour vérifier l'affichage)

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 8
GEOM=$(bash tools/infra/fenetre-jeu.sh 1280x720)   # -> "x,y 1280x720"
grim -g "$GEOM" /tmp/shot.png
```

Voir `docs/progress/captures-ecran.md`. Captures **hors dépôt**.

## Règles

- **Aucune valeur inventée** : ce qui n'est pas établi va en `UNKNOWNS` chiffré.
- Ne casse pas : les habitats et leur production, la pastille « prêt », les
  attractions, le HUD, la boutique, la nurserie.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/238-decorations-bonus.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/resumes.py --query décoration | head -20
python3 tools/resumes.py --query bonus | head -20
grep -rn "decoration\|bonus\|percent" crates/reborn-core/src/*.rs | head
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`.

## Fichiers que tu peux écrire

`crates/reborn-core/src/breeding.rs`, `crates/reborn-app/src/loading/village.rs`,
`companion.rs`, `research/238-decorations-bonus.md`,
`docs/progress/relais-decorations-bonus.md`.

**Interdits** : le reste (`hud.rs`, `quest.rs`, `intro.rs`, `walkers.rs`,
`level_up.rs`, `market.rs`, `birds.rs`, `ecran_demarrage.rs`, `loading.rs`,
`main.rs`, `crates/reborn-core/src/{tutorial,quests,village,anim,progression,shop,audio}.rs`,
`crates/reborn-render/**`, `crates/reborn-formats/**`, `crates/reborn-import/**`,
`tools/**`, `Cargo.toml`/`Cargo.lock`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `docs/prompts/**`).

## Livrables

`cargo test --locked -p reborn-core` et `-p reborn-app` pendant le travail ;
**`./dev check`** une seule fois à la fin ; **ne pousse pas, ne fusionne pas**.
Termine par : SHA complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
