# S1 — Sauvegardes

Branche `agent/sauvegardes`, base `17b102957424976f4716788af5510ff390be47fe`.
Aucune dépendance ajoutée. Captures lues uniquement, sans Ghidra.

- `research/11-save-format.md` corrige les états non nuls et le degré de
  confiance du champ XP. `research/27-saves-fields.md` donne les différences,
  hypothèses et zones inconnues des deux captures.
- `crates/reborn-formats/src/save.rs` ajoute des vues de l'en-tête, des
  18 octets, du profil et de DTData sans changer les sérialiseurs. Les
  offsets avancés du profil dépendent des longueurs de chaînes observées.
- `crates/reborn-formats/tests/save_captures.rs` teste les limites et la
  conservation des octets, avec un test facultatif sur originaux.

## Vérifications réussies

```bash
bash tools/agent.sh env cargo build --locked -p reborn-formats --example xor32_file
bash tools/agent.sh env cargo test --locked -p reborn-formats
for d in /tmp/cap{1,2}/data/com.*; do
  REBORN_CAPTURE_DIR="$d" bash tools/agent.sh env cargo test --locked -p reborn-formats --test save_captures -- --ignored
done
./dev agent check
```

36 tests formats sans captures, puis test local réussi sur chaque capture.
Contrôle global réussi, avertissements existants de compilation et Clippy.
Les 14 comparaisons en clair et après rechiffrement sont exactes pour
Map, QuestStatuses, Breeding, NewAchievements, PlayerVO (réécriture des
valeurs lues), DTData (extrémités conservées) et Collections (neuf octets
finaux conservés explicitement par le test). Aucune garantie sur les autres
fichiers ou variantes. Aucun original ajouté à Git.

Prochaine vérification proposée après revue du SHA par l'intégrateur :
comparer des captures avant et après une dépense connue sans gain d'XP
pour distinguer les compteurs à 8, 12 et 649. Vérifier séparément l'effet
d'une action sur le paresseux. Aucune modification du client dans ce lot.
