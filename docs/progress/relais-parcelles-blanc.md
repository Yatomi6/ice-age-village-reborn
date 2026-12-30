# Tranche 1 ouverte — blanc des parcelles

[Recherche 126](../../research/126-parcelles-blanc.md). La projection du
profil neuf compose maintenant les frames de neige des parcelles ouvertes
après le fond, avant les objets. Les deux ouvertures doivent former une
zone claire continue autour du chemin. Le terrain verrouillé ou sans
parcelle ouverte conserve le fond bleu pâle.

- `cargo test --locked -p reborn-app ground_` réussit (4 tests).
- `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
  lancé avec limite de 30 secondes, compilation réussie. Aucune capture.
  Essai propriétaire en attente.
- U003 à reporter par l'intégrateur dans [UNKNOWNS](../../UNKNOWNS.md).
  Confirmer les dimensions +13c/+13a du modèle (99,0) utilisé par 0073d0ec
  pour le pivot. Le profil initial utilise le rectangle 7 × 7 de 004bba68.
  Le traitement des sauvegardes et du rendu en surface reste hors lot.
