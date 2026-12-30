# Tranche 1 ouverte — blanc des parcelles

[Recherche 126](../../research/126-parcelles-blanc.md). La projection du
profil neuf compose maintenant les frames de neige des parcelles ouvertes
après le fond, avant les objets. Les deux ouvertures doivent former une
zone claire continue autour du chemin. Le terrain verrouillé ou sans
parcelle ouverte conserve le fond bleu pâle.

- `cargo test --locked -p reborn-app ground_` réussit (5 tests).
- `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
  lancé avec limite de 30 secondes, compilation réussie. Aucune capture.
  Essai propriétaire en attente.
- Après le signalement du décalage, le pivot est corrigé selon
  004bd1a8 et 0068455c (7 × 14 dans le village standard). Le modèle
  est créé en mémoire. La question du pivot dans U003 est résolue
  pour ce profil. Nouvel essai propriétaire nécessaire.
