# Consigne · lot `extensions-territoire` — acheter une extension de territoire adjacente

Travaille en français. Lis `AGENTS.md`, le problème **B** de
`docs/progress/problemes-2027-01-01.md`, `research/119-village-zones.md` et
`crates/reborn-core/src/village.rs` (la grille, `GRID`).

Dump des fonctions décompilées (hors dépôt) : `~/tmp/reborn-exports/all.txt`
(`python3 tools/cases.py --addr 0x… --show --lines 40`,
`python3 tools/resumes.py --query expansion`). Binaire :
`~/apks/iav_work/lib/arm64-v8a/libiceage.so` (adresse Ghidra = ELF + `0x100000`).

## Le problème signalé

> « Impossible d'acheter les extensions de territoire (parcelles hors de la
> grille de départ). »

À décoder : **le panneau/le bouton, le prix, la grille, les limites** — et
quelle parcelle est achetable (**adjacente** au territoire possédé).

## Ce que dit déjà la source (à confirmer et compléter)

- l'aide du jeu (`MainHelp_Gameplay_Expansions_Content`, `.LANG`) : « You can
  buy a new expansion **by tapping a piece of land outside your village's
  borders**. The more expansions you have, **the more expensive** the price of
  a new expansion will be. » ;
- clé `.LANG` `MainLand_Expansion_Confirmation` : « Acheter cet agrandissement
  pour `%d` \[29] ? » (monnaie = gland, icône 29) ;
- fonctions repérées : `00517a30` (« tente l'achat d'extension de terrain
  (`MessageLandExpansionConfirm`, `param_1+0x718`) »), panneau
  **Expansion `0x14`** (`00514dec` le ferme), `004e5130` (déblocage
  `Expansion1`), `005094cc` et `0050a68c` (dialogues de l'extension) ;
- `research/119` : dessin du sol (`0052adb0`, `0066338c`, table `019afad0`),
  état de parcelle `+e4`, objets `land_lock`.

## Ce qu'il faut établir (sources Ghidra)

1. **Le geste du joueur** : le clic sur une parcelle verrouillée hors des
   limites — quelle zone est cliquable, comment la parcelle est déterminée, ce
   qui ouvre la confirmation (`MainLand_Expansion_Confirmation`), le panneau
   `0x14` éventuel, et ce qui se passe en cas de refus (solde).
2. **La règle d'adjacence** : comment le jeu décide qu'une parcelle est
   achetable (voisine d'une parcelle possédée ? bord à bord ? diagonale ?) et
   jusqu'où (taille maximale de la grille, nombre d'extensions).
3. **Le prix** : formule (« plus cher à chaque extension »), monnaie (glands
   `29`), table ou constante d'origine, et le débit.
4. **L'état** : où est mémorisé le territoire acheté (grille, `start.data`,
   sauvegarde), ce que devient la parcelle (sol, collisions, `land_lock`,
   `+e4`), et ce que le redémarrage restitue (`REBORN_SAVE_ON=1`).
5. **Les limites** : nombre maximal d'extensions, parcelles impossibles,
   messages d'échec.

## Ce qu'il faut livrer

1. Une **note** (`research/` numéro libre) : le geste, l'adjacence, le prix, la
   grille, l'état, les limites — avec les adresses.
2. L'**implémentation** : cliquer une parcelle verrouillée **adjacente** ouvre
   la confirmation et débite le prix ; la parcelle devient constructible (sol
   débloqué, collision mise à jour) ; le prix monte à chaque achat ; les
   parcelles non adjacentes ou hors limites ne s'achètent pas ; sauvegarde et
   rechargement conservent le territoire.
3. Des **tests déterministes** : adjacence (voisine acceptée, non voisine
   refusée, diagonale selon la source), prix croissant, débit, refus si le
   solde est insuffisant, persistance, limites.
4. Une **capture** montrant une parcelle achetée et la confirmation.

## Capturer ton écran

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

Le menu de debug (`REBORN_DEBUG_MENU=1`, `F1`) peut aider : niveau +1, pièces /
glands, « Sauter le tuto » pour arriver en jeu libre. Voir
`docs/progress/captures-ecran.md`.

## Règles

- **Aucune valeur inventée** : provenance pour chaque constante (adresse, table,
  clé `.LANG`, asset) ; sinon `UNKNOWNS.md`.
- Ne casse rien des lots validés (tutoriel, HUD, P19, menu, inventaire,
  déplacement, pose d'habitat, bébé/ami, éclosion, verrous de boutique, menu
  debug).
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours de
  route, `./dev check` une fois à la fin, commits par responsabilité,
  **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD`, les `UNKNOWNS` ajoutées, la commande de
  lancement recopiée.
