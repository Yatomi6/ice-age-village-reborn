# P14 · Contrôle des cartes

[Mesures et sources](../../research/276-p14-mesure.md). La description et le
prix faussaient la hauteur déduite du seuil blanc. Le fond commence à 524 px
dans les deux variantes. Comparaison anglaise à prix égal et passage français
sur Xvnc privé. Essai propriétaire encore attendu.

Depuis ce worktree, avec un écran virtuel 1920 × 1080 et un dossier privé
hors dépôt pour les fichiers PNG, reproduire ainsi le contrôle local.

```bash
export REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh
cargo test --locked -p reborn-app
cargo test --locked -p reborn-app p14_card_heights -- --ignored
REBORN_P55_LANG=0 REBORN_TEST_SIZE=1920x1080 REBORN_TEST_CAPTURE=/tmp/p144-yt/aligned \
  cargo test --locked -p reborn-app land_expansion_capture -- --ignored --nocapture
```

Résultats locaux dans `/tmp/p144-yt/` avec `aligned-panel.png` (offerte),
`aligned-panel-3.png` (rang de la référence), `superposition.png`,
`superposition-offerte.png` (recadrage translaté), `fr-panel.png` et
`fr-panel-2.png`. Les clics des deux monnaies, l’achat initial et les refus
hors limite ou sans voisin sont testés. 301 tests actifs de l’application et
24 du rendu réussis. Les deux tests privés ont été lancés séparément.

## Inconnue à reporter par l’intégrateur dans UNKNOWNS

Complément U089 proposé. Le choix de la trame 70 et le décalage vertical
de la croix sont mesurés, leur branche native reste inconnue. La capture
Waydroid de la variante gratuite manque pour vérifier sa position absolue.

## Retour sur les captures du propriétaire

Le décor de P14 se limitait au centre et laissait apparaître les boutons
du HUD. Après application du mot 28 de la fiche 0, échelle horizontale
mesurée 2,6600 contre 2,6591 sur la référence. Translation du module
principal −79,6 px contre −79,9 px. Les autres fiches restent en place.

Dans le même répertoire privé, `press-panel-3.png` reprend la langue et le
rang de la troisième capture. Voir `comparaison.png` pour la superposition.
`retour-panel.png` et `retour-panel-2.png` correspondent au parcours français.

Le test de capture exerce désormais l’appui, la sortie, le relâchement et
la fermeture. Différence de pixels entre le repos et le maintien à 1920 × 1080,
ombres comprises, en anglais, sans changement hors des rectangles suivants.

| Bouton | x | y |
|---|---|---|
| Offre | 1003–1363 | 524–959 |
| Glands | 753–1114 | 524–959 |
| Pièces | 1245–1605 | 524–959 |
| Croix | 1663–1767 | 112–206 |

Essai manuel attendu en maintenant le bouton gauche, puis en sortant de
la carte avant de relâcher. La carte et sa barre s’éclairent ensemble,
puis reviennent au repos sans ouvrir la confirmation. Un clic complet
sur la carte ouvre la confirmation. Le disque rouge pâlit pendant l’appui.
