# 90 — Eau visible pendant le zoom initial

Analyse statique de l’APK `libiceage.so` fourni, adresses Ghidra (adresse
ELF + `0x100000`). Aucun essai en jeu n’est inclus.

## Faits établis

- Dans la jointure de `start.data` avec `21_001`, l’objet `ld_water` est
  placé en `(16, -24)` et référence le sprite 606, animation 0 de
  `58.pak_006` ([87](87-selection-compagnon.md), § « Zoom et choix de
  carte »). C’est donc une entrée de la carte, pas un rectangle ajouté par
  le client.
- `FUN_0066545c` teste quatre noms exacts dont `ld_water` et pose le marqueur
  template `+0x141` ([10](10-ghidra-element-tables.md)). Dans le filtre
  `FUN_0073bc64`, un marqueur non nul mène au retour vrai en `0073bd34`.
  Le chemin de dessin poursuit ensuite vers `0073be98` ([87](87-selection-compagnon.md)).
  Ces branches ne fournissent pas de condition permettant d’exclure
  `ld_water`.
- Le zoom de la séquence P55 part de 1 et interpole linéairement jusqu’à
  2,2 en 1000 ms autour de `(-56,147)` (`004c51dc–004c51f4`,
  `006f46c4`, `00869888`, `00869948`, `008699fc`, `007367f0` ;
  [79](79-hud-habitat.md), §§ P55 et « Banc de projection »).
  La projection de la scène applique le zoom et `UI+0x11e50` aux objets
  dessinés (`0073beac–0073c094`, même source).

## Conclusion et limite

La présence de l’eau au zoom initial suit une entrée et un chemin de dessin
explicitement décodés dans l’APK. Les sources examinées ne démontrent pas
qu’il faut supprimer ou masquer ce sprite, ni qu’un facteur d’échelle
particulier est erroné. Une modification Rust visant à le retirer ou à le
redimensionner n’est donc pas sourcée par cette analyse. L’alignement exact
à l’écran (coordonnées projetées de ses bornes et comparaison à l’original)
reste à établir avant de conclure à un défaut de rendu.
