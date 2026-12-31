# Consigne · lot `renommage-village` — l'événement de renommage du village

Travaille en français. Lis `AGENTS.md`, puis
`docs/progress/problemes-2026-12-30.md` (le point « renommage du village ») et
`research/232-tuto-eclosion-renommage.md` (recherches négatives du lot
supprimé) si le fichier existe encore.

## Le retour du propriétaire

> « Il manque **l'événement de renommage du village**. »

Après le tutoriel, le jeu original fait **nommer son village** au joueur. Chez
nous, cet événement n'existe pas.

## Ce qu'il faut établir

1. **Le moment** : quand le renommage se déclenche-t-il dans le binaire — une
   étape du tutoriel, un seuil, une quête, le premier `Continue` après la
   récompense ? Cite la fonction et la condition (`004e7784`, `006f9fc8`,
   `0050b734`, `004d5bf0`… selon ce que tu trouves).
2. **L'écran** : panneau de saisie ? clavier logiciel (widget Android) ? Choix
   dans une liste ? Quelle table (`19_0xx`) porte ses fiches, quel texte
   (clé `.LANG`) ? Donne les fiches et les positions.
3. **Le champ du profil** : où le nom du village est-il stocké (sauvegarde
   `IceAgeMap` / en-tête, table du profil) et comment est-il relu à l'affichage
   (barre du HUD ? écran de chargement ?).
4. **L'écriture** : quelle fonction valide la saisie et écrit le nom ?

## Ce qu'il faut livrer

Si l'écran et la condition sont sourçables : l'**événement** (ouverture au bon
moment) et le **champ** (nom saisi → profil) avec un test déterministe.
Si une partie n'est pas établie : `UNKNOWNS` chiffré, et **aucun écran
inventé** — c'est la règle d'or.

⚠️ Ne casse pas : le tutoriel (P24/P8, guidage, P6, P30), le HUD, la réplique
de Sid, la marche, la caméra.

## Capturer ton écran (écran virtuel, invisible)

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/243-renommage-village.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/resumes.py --query renom | head -20
python3 tools/resumes.py --query village | head -20
grep -rn "village_name\|nom du village" crates/reborn-core/src/*.rs | head
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh` (`lang/`, `tables/`).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`, `loading.rs`, `intro.rs`,
`crates/reborn-core/src/{tutorial,progression}.rs`,
`research/243-renommage-village.md`,
`docs/progress/relais-renommage-village.md`.

**Interdits** : le reste.

## Livrables

`cargo test --locked -p reborn-app` pendant le travail ; **`./dev check`** une
seule fois à la fin ; **ne pousse pas, ne fusionne pas**. Termine par : SHA
complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
