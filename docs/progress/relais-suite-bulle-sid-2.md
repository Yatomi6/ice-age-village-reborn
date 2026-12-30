# Tranche 1 ouverte — suite de la bulle de Sid, deuxième lecture

[Preuves et branches ARM64](../../research/148-suite-bulle-sid-2.md).
Le retour du propriétaire invalide le déclenchement de [144](../../research/144-suite-bulle-sid.md).

## Parcours reproduit

Profil neuf français, cache local, affichage virtuel 1280 × 720, clics et
journaux uniquement. Aucune capture ni validation visuelle.

1. Après l'achat du compagnon et la montée au niveau 2, fermer P11.
   004d1858 arme l'offre Breeding1 avant la file de 004e7784.
2. 006f611c lance 00499958 sur l'acteur 1 avant l'attente de 1000 ms.
   Après les sept répliques P55, même action sur l'acteur 0 (Sid).
   Dans les deux cas, arrêt puis ancrage direct 008699d4. Les deux
   traces du dernier parcours indiquent le même zoom. La bulle suit
   le porteur et ne commande aucun mouvement de caméra.
3. Cliquer sur la bulle de Sid. 0071f160 ouvre P24 via 006c89b0,
   006f36cc et 006f4ae8. Le titre et le corps proviennent de 21_003.
   Un clic au milieu du texte laisse P24 ouvert. Seul le bouton
   d'acceptation ouvre P8 par 004e5064.
4. 19_008 fournit le fond, le portrait et la croix. Titre 006ce050,
   deux lignes de tâches 006ce6b0 et 006ce860, pictogrammes, compteurs
   initiaux puis libellés de 21_004 localisés. La croix ferme le panneau.
   Un clic supplémentaire n'a pas rouvert la présentation.

## Proposition pour UNKNOWNS, U038 (intégrateur)

- La file est reproduite aux transitions observables. Le délai interne
  exact de libération de 00499a7c, les poses intermédiaires de 0071ed54
  et la condition de reprise de marche via 01984190 restent ouverts.
  Le porteur peut repartir. Aucun verrou permanent sur la bulle.
- P24 et P8 couvrent la définition unique du profil testé. Restent à
  vérifier les transformations 0072f248, les variantes de langue et de
  taille de texte, les transitions, l'état enfoncé, le plafond d'échelle
  de 00543434 et la composition des récompenses de P8 (006ce2e4).
  Le bouton de navigation conditionnel de la première tâche est omis
  faute de résolution 0050d0e4 établie dans le client. Pas de progression
  ni de sauvegarde de quête ajoutée.
- La base 40139c0 a besoin de tolérer la pose vide de P11 pour atteindre
  cette étape. Sur main, 1b1c5da la filtre déjà. Vérifier ce recouvrement
  à l'intégration ainsi que les changements concurrents de village.rs.

## Vérification

Filtres quest et story passés (six et trois tests). Parcours rejoué sans
sondes. Contrôle complet en fin de lot. Essai propriétaire encore requis.

```bash
cargo test --locked -p reborn-app quest
cargo test --locked -p reborn-app story
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
./dev check
```
