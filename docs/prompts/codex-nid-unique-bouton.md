# Prompt Codex — un seul œuf par habitat, bouton « Breeding In Progress » + temps restant

Travaille en français. Lis `AGENTS.md`, `research/269-animaux-doublons.md`
(lot des doublons de rachat), `research/268-achats-bebes.md`,
`docs/progress/codex-animaux-doublons.md` et `docs/progress/problemes-2027-01-01.md`
(problème **F**).

Dump des fonctions décompilées (hors dépôt) : `~/tmp/reborn-exports/all.txt`
(`python3 tools/cases.py --addr 0x… --show --lines 40`,
`python3 tools/resumes.py --query breeding`). Binaire :
`~/apks/iav_work/lib/arm64-v8a/libiceage.so` (adresse Ghidra = ELF + `0x100000`).

## Ce que dit le propriétaire

> « Dans le vrai jeu, il n'est pas possible d'avoir deux œufs sur un même
> habitat en même temps : le bouton d'achat de bébé se transforme en :
> **Breeding In Progress : temps restant**. »

Deux choses à faire :

1. **Interdire le deuxième œuf** sur un habitat qui a déjà un œuf en cours
   (ponte, incubation, prêt, expiré — vérifier selon les états de l'original) ;
2. **Le bouton d'achat de bébé** (fiche 3 de P6) affiche alors
   **`MessageContextButtonBabyBreedInProg`** = « Breeding In Progress »
   (`22.pak_000`, clé vérifiée) **suivi du temps restant** — la durée restante
   de l'œuf, comme déjà affichée dans P30 (`MessageBreedingMenu_UntilRdy` =
   « %s until ready » / « Prêt dans %s » en FR, ou `MessageBreedingMenu_TimeTilSick`
   quand le nid est prêt ; `nest_remaining`, `format_timer`, `GameTimeShortSecond(s)`
   déjà utilisés dans `companion.rs`).

## Ce qu'il faut établir (sources Ghidra)

1. **Le libellé** : `00573104` (état de la fiche 3 de P6) — quel état passe le
   bouton sur `MessageContextButtonBabyBreedInProg`, et **comment le temps
   restant est composé** (même ligne ? deux lignes ? `%s` ? séparateur ?) ;
   captures/original privées : `/tmp/ref-breeding-in-progress.png`.
2. **La règle** : quels états d'œuf bloquent un nouvel achat (ponte,
   incubation, prêt, expiré), et ce qui se passe au clic (refus, message
   `MessageBreedingMenu_AlreadyBreeding` ?) ;
3. **Le temps affiché** : quel délai (`nest_remaining`, `21_001` : les deux
   durées d'incubation/disponibilité lues par `village_egg_lifecycle`), et son
   formatage (`format_timer`).

## Ce qu'il faut livrer

1. Une **note** (`research/` numéro libre) : le libellé, la condition, la règle
   d'unicité, le format du temps — avec les adresses.
2. L'**implémentation** : la fiche 3 de P6 change de libellé quand un œuf est
   en cours et affiche le compte à rebours ; le clic n'achète plus ; **un seul
   œuf par habitat** (espèce confondue ou non, selon la source) ; les autres
   fiches et l'achat d'un premier bébé restent inchangés.
3. Des **tests déterministes** : libellé normal quand aucun œuf ; libellé
   « Breeding In Progress » + temps quand un œuf est en cours ; clic refusé ;
   après éclosion, l'achat redevient possible ; pas de second œuf (la nurserie
   garde un seul œuf) — rejoindre `market_repurchase_with_three_members`.
4. Une **capture** de la fiche P6 avec le bouton transformé.

## Capturer ton écran

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 REBORN_DEBUG_MENU=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

Le menu de debug (`F1` → « Sauter le tuto ») met le village au niveau 2 avec les
3 paresseux : acheter le 4ᵉ déclenche un œuf, pratique pour voir le bouton.
Voir `docs/progress/captures-ecran.md`.

## Règles

- **Aucune valeur inventée** : provenance pour chaque constante (adresse, table,
  clé `.LANG`, asset) ; sinon `UNKNOWNS.md`.
- Ne casse rien des lots validés (tutoriel et son saut, HUD, P19, menu,
  inventaire, déplacement, renommage, bébé/ami, éclosion, verrous de boutique,
  rachat sans doublon, menu debug).
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours de
  route, `./dev check` une fois à la fin, commits par responsabilité,
  **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD`, les `UNKNOWNS` ajoutées, la commande de
  lancement recopiée.
