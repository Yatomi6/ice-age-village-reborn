# Relais V2 — vol ambiant non établi

[Enquête 115](../../research/115-v2-oiseaux.md). Les premières références retrouvées
concernent un événement et le mini-jeu. Aucun changement Rust. V2 reste ouvert.

## Entrée proposée à l’intégrateur pour UNKNOWNS.md

V2 — Quel identifiant graphique correspond aux oiseaux du village ?
Retrouver le créateur, le stockage des instances, la boucle et le temps
de déplacement, puis la passe de dessin et, si liste 0, la priorité +284
et la clé de tri. Aucun rattachement démontré aux marcheurs.

## Reproduction

Depuis la racine, avec le cache indiqué ci-dessous pour les fichiers de carte.

```bash
python3 tools/cases.py --dossier env_footprintbird
python3 tools/cases.py --dossier ani_littlebird
for q in oiseau vol trajectoire; do python3 tools/resumes.py --query "$q"; done
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Lancement interrompu volontairement par timeout après 12 s au second essai.
Aucune capture ni validation visuelle. Le propriétaire retrouve la
prévisualisation existante, sans ajout de vol. Contrôle final par `./dev check`.

## Deuxième passage — système ambiant

[Enquête 115, deuxième partie](../../research/115-v2-oiseaux.md).
Le champ snow sert au terrain. L'unique animation de 17_000 se limite
à la frame 56. Les objets +480, +488 et +490 ont un placement identifiable,
sans trajet d'oiseau démontré. Aucun changement Rust ni contrôle visuel.
La commande de lancement ci-dessus conserve le village existant.

Complément proposé pour UNKNOWNS.md — V2 reste ouvert. Identifier une
ressource animée distincte ou un pilote externe de position. Pour +490,
il manque un appelant de 0052e054 donnant la banque et l'animation.

Contrôles reproductibles depuis la racine, puis `./dev check` en fin de lot.

```bash
sed -n '276030,276118p;281204,281218p;281350,281380p;282538,282645p;373154,373186p' ~/tmp/reborn-exports/all.txt
bash tools/agent.sh env cargo run --locked -p reborn-formats --example bsprite_probe -- /var/tmp/reborn-p55.qVWSpREh/meta/17_000.bin
tail -c 36 /var/tmp/reborn-p55.qVWSpREh/meta/17_000.bin | od -tx1
```

## Piste sonore — chaîne Villager identifiée

Deux variantes sonores de /46 entrée 7 passent par le gestionnaire du
village ordinaire. Voir l'enquête 115 pour les branches et le tri.
Aucun changement Rust. Prévisualisation lancée sous timeout de 6 s,
sans capture ni validation visuelle. Le propriétaire doit retrouver
le village existant, sans nouvel oiseau ajouté par ce lot.

Proposition pour UNKNOWNS.md (intégrateur) — V2. Vérifier la ressource
réellement chargée pour /46 entrée 7 après téléchargement, UI+acd,
g_preferSDFolder et le plafond 006e8494 au stade du tutoriel observé.
Le cache testé ne fournit aucune des animations requises. L'association
des trois autres sons à leurs objets reste inconnue.

```bash
b=~/apks/iav_work/lib/arm64-v8a/libiceage.so
grep -i bird ~/iav-cache/audio/manifest.tsv
strings -tx "$b" | grep -Ei 'bird|Villager'
readelf -rW "$b" | grep -E '01883198|018352a8|01835178|01835190|018351e0|01835228'
llvm-objdump -d --start-address=0x3adf04 --stop-address=0x3adf28 "$b"
llvm-objdump -d --start-address=0x622068 --stop-address=0x62242c "$b"
sed -n '467154,467205p;467369,467505p;489743,489824p;490299,490338p;492994,493036p' ~/tmp/reborn-exports/all.txt
bash tools/agent.sh env cargo run --locked -p reborn-formats --example bsprite_probe -- /var/tmp/reborn-p55.qVWSpREh/meta/46_007.bin
./dev check
```
