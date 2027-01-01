# Consigne · lot `famille-reunie` — les chiffres du bonus dans l'interface « famille réunie »

Travaille en français. Lis `AGENTS.md`, le problème **M** de
`docs/progress/problemes-2027-01-01.md`, `research/98-compagnon-p6.md`,
`research/226-interface-animaux.md` et `research/265-bonus-decoration-fiche.md`.

Dump des fonctions décompilées (hors dépôt) : `~/tmp/reborn-exports/all.txt`
(`python3 tools/cases.py --addr 0x… --show --lines 40`,
`python3 tools/resumes.py --query famille`). Binaire :
`~/apks/iav_work/lib/arm64-v8a/libiceage.so` (adresse Ghidra = ELF + `0x100000`).

## Le problème signalé par le propriétaire

> « L'interface de famille réunie n'a pas les chiffres de bonus de pièces
> affichés. »

Aujourd'hui, `crates/reborn-app/src/loading/companion.rs` → `Reunion` charge la
table **`19_002`** (17 fiches) et ne peint que trois textes :

| fiche | clé `.LANG` | contenu |
|---|---|---|
| 6 | `MessageFamilyComplete_Title` | « FAMILLE RÉUNIE ! » |
| 7 | `MessageFamilyComplete_Desc` | « La famille %s est réunie ! Regarde comme ils sont heureux ! » (`%s` = titre de l'espèce) |
| 14 | `MainContinue` | le bouton |

La clé **`MessageFamilyComplete_Info`** existe dans `22.pak_000` / `22.pak_001` :
`+\[22]%d/%s` — elle n'est **jamais lue** par le client. C'est très
probablement la ligne de bonus (un nombre et une icône `\[22]`), à confirmer.

L'écran est ouvert par `Habitat::advance_arrival` quand l'effectif atteint
**4** (`on_entity_event(12, …)`, `guide6 = GUIDE6_REUNION`) ; son bouton
(`Reunion::hit`, fiche 11) la referme.

## Ce qu'il faut établir (sources Ghidra)

1. **Ce que l'original affiche** dans ce panneau : la ou les lignes
   supplémentaires (position, fiche de `19_002`, police, clé `.LANG`), en
   particulier la ligne **`MessageFamilyComplete_Info`** ;
2. **Ce que sont ces chiffres** : `%d` et `%s` — bonus de pièces de la famille
   complète ? pourcentage ? valeur courante / valeur suivante ? ;
3. **D'où vient la valeur** : la même source que le **bonus de décoration**
   (`005f28ec`, `21_001` `ints[7]`) ou celle du **rendement de l'habitat**
   (`habitat_yield`, `bonus_for`, `compute_deco_bonus_pct`, `21_001`) —
   **décoder la fonction qui remplit ce texte** et ne rien inventer ;
4. **Quand elle s'affiche** : à la réunion (4 occupants) seulement, ou aussi
   ailleurs ; et si elle change avec le bonus des décorations autour de
   l'habitat.

## Ce qu'il faut livrer

1. Une **note** (`research/` numéro libre) : la ligne et sa source, avec les
   adresses et la clé `.LANG`.
2. L'**implémentation** dans `Reunion` : la ligne de bonus est peinte sur la
   bonne fiche de `19_002`, avec la police et l'alignement de l'original (même
   mécanique que la ligne BONUS de la fiche P7, `research/265`) ; le texte est
   composé depuis le `.LANG` et la valeur calculée.
3. Des **tests déterministes** : texte composé depuis `MessageFamilyComplete_Info`
   pour une famille à 4 occupants, avec la bonne valeur ; pas de ligne pour un
   autre panneau ; le bouton et la fermeture restent intacts.
4. Une **capture** du panneau ouvert (écran virtuel).

## Capturer ton écran

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

Voir `docs/progress/captures-ecran.md`.

## Règles

- **Aucune valeur inventée** : provenance pour chaque constante (adresse, table,
  clé `.LANG`, asset) ; sinon `UNKNOWNS.md`.
- Ne casse rien des lots validés (tutoriel et son saut, HUD, P19, menu,
  inventaire, déplacement, renommage, bébé/ami, éclosion, animaux, bonus de
  décoration, menu debug).
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours de
  route, `./dev check` une fois à la fin, commits par responsabilité,
  **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD`, les `UNKNOWNS` ajoutées, la commande de
  lancement recopiée.
