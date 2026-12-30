# Relais V2 — vol du type 0 implémenté, essai propriétaire attendu

[Enquête 115](../../research/115-v2-oiseaux.md), cinquième enquête.
Le client utilise /58 entrée 2 du cache. Les 25 créations initiales sont
réparties sur la carte. Le compteur ajoute ensuite un groupe à la fois.
Les groupes traversent le village vers le haut et la droite, avec leur
propre horloge et une clé recalculée dans le tri du monde. Attendre dans
le village après les dialogues. Le délai de création ne donne aucune
garantie de passage dans le champ.

```bash
bash tools/agent.sh env cargo test --locked -p reborn-app birds
./dev check
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Trois tests ciblés réussis, dont un passage dans le champ simulé.
Contrôle global réussi avec avertissements. Démarrage testé sur Xvnc
privé avec REBORN_BENCH_FRAMES=120, 761 placements chargés. Aucune
capture ni validation visuelle.

## Inconnues proposées à l’intégrateur pour UNKNOWNS.md

V2 reste ouvert pour confirmer visuellement les silhouettes et la fréquence.
Le client couvre le profil neuf ordinaire sans événement ni contexte
+1ba0 actif. Vérifier en exécution les transitions +f56/+1ba0, +b70,
le doublement 019b5747 et les options événementielles. Les tirages ont
un état propre au vol, sans synchronisation avec les autres consommateurs
du jeu. Le pas est celui de la projection, sans trace comparative de +cc0.

## Historique des recherches précédentes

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

## Suite du 30 décembre — apparition occasionnelle

[Enquête 4](../../research/115-v2-oiseaux.md) — Critter type 0 relie
un compteur, des formations possibles dans /58 entrée 2, une translation
sans grille et une clé de priorité 7. Le type 2 au délai plus long
sélectionne des animations statiques. Aucun changement du client, aucune
capture. Le propriétaire ne verra pas de nouveau vol.

À reporter dans UNKNOWNS par l'intégrateur — V2 : identifier les sujets
des animations 0–2 et 4 de 58.pak_002, vérifier les gardes du tutoriel,
les bornes de 00677468 et le cycle de vie avant tout portage.

Contrôles depuis le worktree, en complément de la lecture du dump et
du relevé des étapes par le parseur Rust hors dépôt :

```bash
b=~/apks/iav_work/lib/arm64-v8a/libiceage.so
readelf -rW "$b" | grep -E '^0+1833f(38|50|a0|e8) |^0+1834048 '
llvm-objdump -d --start-address=0x613788 --stop-address=0x613e80 "$b"
sed -n '387150,387425p;387700,387816p;486340,486410p' ~/tmp/reborn-exports/all.txt
for i in 2 3; do
  bash tools/agent.sh env cargo run --locked -p reborn-formats --example bsprite_probe -- "/var/tmp/reborn-p55.qVWSpREh/meta/58.pak_00$i.bin"
done
./dev check
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
