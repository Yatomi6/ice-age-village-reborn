# Relais — récompenses du niveau 2

[Décodage et branches de dessin](../../research/138-levelup-recompenses.md).
Le lot conserve la composition des 74 fiches dans level_up.rs et corrige
le déplacement des enfants du fond, y compris les zones de clic. La fiche
25 reste hors écran après ancrage. 27–31 accueillent les deux récompenses
puis les trois déblocages. Le bandeau vient de 61. Pas de modification du
solde ni des sauvegardes.

## Vérification

- `cargo test --locked -p reborn-app level_up` — 11 tests réussis, dont
  barème synthétique, refus des branches inconnues et déplacement conjoint.
- Lancement ci-dessous avec sondes temporaires retirées. Vérification du
  chargement des cinq icônes, simulation des achats via FirstFamily,
  sortie de la file, ouverture effective du panneau au niveau 2, passage
  dans le dessin et test hit au centre du bouton. Sans capture ni
  comparaison visuelle. Parcours manuel complet et fermeture à valider.
- Contrôle final par `./dev check` et `./dev agent finish`.

## Proposition U038 pour l'intégrateur

Vérifier la correspondance exacte des polices +28d8 et +28e8 avec les
atlas locaux (recherche 117), le panneau utilise le rendu texte existant
du HUD. Étendre 006aea64 aux profils avec promotions et modèles acquis,
005e0850 aux autres effectifs et aux paliers +b08 non nuls. Établir
+954 pour les callbacks au-delà du niveau 2. Le lot couvre le profil
neuf du premier village au niveau 2. Tranche ouverte.

## Essai après intégration

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Après l'achat de l'ami, vérifier le titre centré, le message, le bandeau,
puis dans l'ordre un gland, soixante pièces, le castor, le bain de boue
et le champignon. Le bouton du bas doit ouvrir le second dialogue.
