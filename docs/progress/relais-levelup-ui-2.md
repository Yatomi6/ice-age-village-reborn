# Relais levelup-ui-2

[Sources et branches](../../research/132-levelup-ui-2.md). Le HUD transmet
la langue à LevelUp. Le titre français charge la frame 80. Le titre et le
nombre sont centrés ensemble selon la largeur logique et les mesures de
36_004. La planche et le décor sont activés explicitement. Le test du fond
reprend ses vrais drapeaux. Aucun changement de police ou d'échelle.

`cargo test --locked -p reborn-app level_up` passe (9 tests). Sur Xvnc privé
1280 × 720 sans capture, le journal confirme AnimalPanel, Exhausted, niveau 2
et composition chargée. Fermeture non rejouée. Contrôle final par `./dev check`.

## U038 à reporter par l'intégrateur dans UNKNOWNS.md

Lever le doute sur le paquet et le centrage des fiches 4 à 7 pour les langues
du HUD. Garder ouverts les filtres complets de 006aea64, les valeurs +954 et
+b08, les récompenses 26 à 32, les cases 47 à 60, le bandeau 61 et la
position effective de 25. Aucun contenu ajouté pour ces fiches.

## Essai propriétaire

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Passer les six répliques, ouvrir le tiroir puis la boutique, choisir la carte,
confirmer la pose, toucher l'animal et acheter le compagnon. Vérifier le titre
français avec un seul 2, l'ensemble centré, le message et le bouton Continuer.
