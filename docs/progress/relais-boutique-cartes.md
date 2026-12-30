# Relais · lot `boutique-cartes` (B1, B2, B3, B5, B6)

Branche : `agent/boutique-cartes`. Travail du 30 décembre 2026.
Périmètre : `crates/reborn-app/src/loading/market.rs`, `coin_price.rs`,
`research/95-boutique-cartes.md`, ce fichier, plus un nouveau module
`crates/reborn-core/src/shop.rs` (déclaré dans `reborn-core/src/lib.rs`,
personne d'autre n'y touche).

## Résultat par écart

| ID | État | Ce qui est fait / ce qui manque |
|---|---|---|
| **B1** | avancé (non validé) | Liste active des catégories décodée (`FUN_004cff30` : 8 si offres, puis 0, 1, 2, 10, 7) et rendue en six libellés localisés sur les fiches texte `84..89` (`Nouveautés, Animaux, Attractions, Décorations, Amis, Spécial`). Reste non décodé : surbrillance/frame de l'onglet sélectionné (`w9` de `0049437c`) et défilement par glissement. |
| **B2** | bloqué | La pagination 12 emplacements de `005f1edc` est décrite dans [95](../../research/95-boutique-cartes.md), mais le tri/filtre complet de `006aea64` et le dessin des fiches (`005faf64`, décompilation impossible) ne sont pas établis. Aucune carte supplémentaire n'est ajoutée sans preuve. |
| **B3** | bloqué | Portefeuille neuf sourcé : `0080834c` → 5000 et 20. La barre est la fiche `134` (`24_004` frame 444) et les fiches `135..137`. Les lecteurs de texte des soldes ne sont pas identifiés ; rien n'est dessiné. |
| **B5** | bloqué | Bouton d'information `36` (`28_000` frame 76/77) et zone d'appui `004db4c0` établis. La condition et l'ancrage du point d'exclamation ne sont pas trouvés (`005faf64` non décompilable). |
| **B6** | bloqué | Chemin d'appui `00646124 → 004db41c → 004db4c0`, relâchement `004db824`, bascule `+fa8 → +fc0` par `005faecc` décrits. Le verso (champs, textes, mise en page) n'est pas décodé ; aucun achat n'a été déclenché. |

Aucun écart n'est déclaré validé : seul le propriétaire le fait après
comparaison.

## Commandes exécutées

```bash
./dev doctor
cargo test --locked -p reborn-core shop
cargo build --locked -p reborn-app
timeout 8 env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 \
  target/debug/reborn-app /var/tmp/reborn-p55.qVWSpREh
# lecture seule Ghidra, copie privée hors dépôt :
cp -a /home/yatomi/tmp/ghidra_proj_shop /tmp/ghidra_proj_shop
/home/yatomi/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless \
  /tmp/ghidra_proj_shop iav -process libiceage.so -noanalysis -readOnly \
  -scriptPath tools/ghidra -postScript DecompAt.java 0x4cff30 0x49437c ...
```

`./dev check` s'arrête avant le build sur un lien Markdown local cassé qui
n'appartient pas à ce lot : `docs/prompts/relais-suite-niveau2.md` ligne 39
référence le lien Markdown relatif `84-suite-dialogue.md` (au lieu de
`../../research/84-suite-dialogue.md`). Ce fichier est réservé à
l'intégrateur ; à corriger côté intégration.

Vérifications faites hors `links.py` : `cargo build --workspace`, `cargo test
--workspace`, `cargo clippy --workspace --all-targets` et tests Python
passés localement (voir journal ci-dessous).

## Comparaison visuelle

Non faite en privé : la machine n'a pas `Xvfb` et la fenêtre lancée sur la
session Wayland n'est pas listée par `hyprctl clients` (capture `grim` =
bureau seul). Le rendu des six libellés reste donc à comparer à l'original
par le propriétaire.

## Reste non vérifié

- Position exacte et état sélectionné des six onglets (libellés sur `84..89`).
- Catalogue complet (B2), soldes (B3), point d'exclamation (B5), verso (B6).
- Aucune interaction d'achat n'a été déclenchée.

## Entrées `UNKNOWNS` proposées (à ajouter par l'intégrateur)

- **U031 — Boutique P19, catalogue** : contenu exact de la liste filtrée/triée
  (`006aea64`, `006afecc`) et dessin des 12 emplacements par page
  (`005f1edc`, `005faf64` non décompilable) sur le profil neuf.
- **U032 — Boutique P19, soldes** : fonction de lecture des montants de la
  barre supérieure (fiche `134`/`135..137`, format `00730534`) et lien avec
  les cases 0/1 du portefeuille.
- **U033 — Boutique P19, information** : condition et ancrage du marqueur
  d'exclamation (B5) ; verso de la carte et champs de statistiques (B6).

## Jalon propriétaire

```bash
./dev doctor
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Attendu : le panneau SHOP affiche les six catégories (`Nouveautés, Animaux,
Attractions, Décorations, Amis, Spécial`) sur la colonne gauche. Les autres
écarts (B2, B3, B5, B6) restent ouverts et ne doivent pas être jugés.
