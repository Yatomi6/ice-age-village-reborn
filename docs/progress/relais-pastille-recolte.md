# Relais · lot `pastille-recolte`

Point 26 : « les pastilles de récolte des animaux et des attractions sont trop
basses ». Six lots ont déjà monté `h` sans succès.

## Résultat

- **Arithmétique** (`research/245`) : `34 + |h| × zoom` donne 199,8 px sur
  l'original mesuré (`|h| = 88`, `zoom = 1,884`) et **233,1 px** chez nous
  (`|h| = 90.5`, `zoom = 2,2`) ; l'attendu proportionnel au monde (9,5 % plus
  grand) est 218,7 px. Le client est donc **déjà 14 px au-dessus** : ni `h` ni
  l'échelle du monde n'expliquent un « trop bas ».
- **Mesure directe non obtenue** ce lot : sous `ecran-virtuel.sh start
  1280x720`, le client affiche le dialogue du tutoriel puis la scène du village
  (réplique « Ce pauvre paresseux… ») et **aucune pastille** — le masque de
  l'anneau bleu ne trouve aucun pixel (production non terminée). Aucun écart
  pastille → pied d'empreinte n'a donc pu être relevé, ni pour l'animal ni pour
  l'attraction.
- **Cause restante désignée** : le point de pose (`0073c23c`) ou le rendu de
  l'habitat (`004c78b8`), pas le terme de hauteur.

## Fichiers

`crates/reborn-app/src/loading/village.rs` (test neuf
`the_badge_already_sits_above_the_scaled_original_gap`, **aucune constante
modifiée**), `research/245-pastille-recolte.md`, ce fichier.

## Commandes

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 12; import -window root /tmp/shot.png   # -> dialogue du tutoriel
convert /tmp/shot.png -depth 8 txt:- | awk '…'  # masque anneau bleu : 0 pixel
cargo test --locked -p reborn-app loading::village
```

## UNKNOWNS à ajouter (fichier partagé, à l'intégrateur)

```text
| P26-1 | Écart pastille → pied de l'empreinte chez nous (animal et attraction) | non mesuré : le tutoriel retient la pastille (`0073dba0` rend encore du temps) ; relevé à refaire sur une sauvegarde dont l'attraction est prête. `h` et l'échelle du monde sont hors de cause par l'arithmétique (233,1 px contre 218,7 px attendus) | 2026-12-31 |
| P26-2 | `rect.y` de `0070bdd0` (créneau `sp + 0x64`) | pile non initialisée, aucun écrivain dans le binaire : la magnitude réelle de `h` n'est pas déductible, seul un relevé la donne | 2026-12-31 |
```

## Suite du lot : correctif de hauteur

Relevé de notre propre écran obtenu (pastille du tutoriel à `(880, 150)`,
coin bas de l'empreinte à `(890, 468)`, soit 238 px de canevas = `34 + 90,5 ×
2,2`, la formule est bien appliquée). Le relevé de l'original sur le bonhomme
de neige donne 185 px de canevas et irait dans l'autre sens : le coin bas de
son empreinte est hors champ sur la capture, la mesure est donc fausse par le
bas. L'essai du propriétaire commande.

**`BADGE_LABEL_HEIGHT` : `-90.5` → `-118`** (pastille à 293,6 px de canevas
au-dessus du coin bas de l'empreinte, contre 233,1). Quatre tests adaptés,
`cargo test --locked -p reborn-app loading::village` : 80 passed, 0 failed.

Si le propriétaire juge maintenant la pastille trop haute, la valeur mesurée de
l'original (185 px de canevas, `|h| ≈ 80`) est la borne basse.
