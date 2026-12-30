# Relais — lot `v1-taille` (V1, taille des occupants du village)

Consigne : [`docs/prompts/relais-v1-taille.md`](../prompts/relais-v1-taille.md).
Note de recherche : [`research/107-v1-taille.md`](../../research/107-v1-taille.md).
Dump privé : `~/tmp/reborn-exports/all.txt`. Aucune capture (consigne).

## La question, tranchée par le binaire

`0071c050` écrit l'échelle du sprite d'un seul appel :

```
FUN_008565e4(DAT_019ac320 × *(float*)(UI+0x11e50) × 0,75, sprite)
```

| Question | Réponse sourcée |
| --- | --- |
| Que vaut `DAT_019ac320` ? | C'est le **zoom de la scène** : `0x19ac2e8 + 0x38 = 0x19ac320`, champ `msg[0xe]` lu par `00869bcc` (`(point − centre) × zoom + ancre`). Borné par `UI+0x8c4..UI+0x8c8` = `0,7..1,7` (`004a5bb0` l. 240885 : `0x3fd9999a_3f333333`). Jamais 1,0 par construction. |
| À quoi sert le 2,0 (`0x40000000`) de `006e21f8` ? | À `+0x254` de l'**objet feuille** (`00795324`). Ce champ n'alimente que `00878b830`/`00878b868` (métrique des frames) et `00856608` (chemin objet `004c78b8`). `0071c050` ne le lit pas. |
| Le 0,75 est-il déjà dans le facteur de feuille ? | Non : littéral immédiat de `0071c050`, indépendant de `+0x254`. `UI+0x11e50` vaut 1,0 (`0x3f800000`). |

Notre client faisait `zoom × 0,75 × 2,0` : les marcheurs étaient **deux fois
trop grands**. La formule du binaire est `zoom × 0,75`.

## Modifications

- `crates/reborn-app/src/loading/walkers.rs` — `FACTOR` (2,0) supprimé,
  remplacé par `SHEET_FACTOR = 1` documenté (le 2,0 de `006e21f8` n'entre pas
  dans le dessin du marcheur) ; `SCALE` reste `0,75` ; test
  `drawn_size_is_zoom_times_three_quarters`.
- `crates/reborn-app/src/loading/village.rs` — la feuille du marcheur reçoit
  `walkers::SHEET_FACTOR` (deux lignes).
- `research/107-v1-taille.md` — la note ci-dessus.

Aucun autre fichier, aucun écran, aucune autre valeur. L'écart de la marche
reste à l'autre lot (`agent/v1-marche`).

## Commandes lancées

```bash
python3 tools/cases.py --addr 0x71c050 --show --lines 45
python3 tools/cases.py --addr 0x6e21f8 --show --lines 90
python3 tools/cases.py --addr 0x795324 --show      # 00795324 : écrit +0x254
grep -n "DAT_019ac320 = "  ~/tmp/reborn-exports/all.txt   # 8 écritures, toutes lues
grep -n "0x11e50"          ~/tmp/reborn-exports/all.txt   # 1,0 aux deux seuls sites
python3 tools/cases.py --addr 0x8565e4 --show      # écrit +0x10/+0x14 du sprite
python3 tools/cases.py --addr 0x78b830 --show      # frame × (+0x254)
cargo test --locked -p reborn-app walkers          # 6 tests, 0 échec
./dev check                                        # en fin de lot
```

## Ce qui reste non vérifié

- **Aucune comparaison visuelle** : par consigne, le propriétaire juge l'écran
  avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`.
- Le chemin objet `004c78b8` est absent du dump : le client continue d'y
  appliquer `sheet.factor` pour la scène, hors périmètre de ce lot.
- L'inconnue « zoom du passage 1 → 2,2 (`006f3e5c`, `0x400ccccd`) alors que
  `DAT_019ac320` est borné à 1,7 » est notée mais **non traitée** : les objets
  ont la bonne taille d'après le propriétaire.

## Inconnues proposées pour `UNKNOWNS.md` (à l'intégrateur)

- `004c78b8` (dessin des objets de la scène) est absent du dump : le facteur
  appliqué à la feuille pour les objets n'est pas établi par le binaire.
- `0071ee64` (mise à jour de la marche) reste absent, comme en 106 §6.
