# Relais — chargement-images-3

## Résultat

- Le mode `--splash` accepte maintenant un cache portant `.import-v1` tout en
  gardant les validations de chemin de `directory()`. Un test distingue ce
  refus historique d'une erreur de lecture de l'APK.
- La commande `cargo run --locked -p reborn-import -- --splash
  ~/apks/iav-orig-resign.apk /var/tmp/reborn-p55.qVWSpREh` réussit ; les neuf
  fichiers de `LOADING_ASSETS` sont identiques octet pour octet aux membres APK.
- Le client affiche l'image de logos extraite sur blanc, puis le fond de
  chargement et la barre, avant le P55 déjà implémenté. Le P55 reste un preview
  de développement ; l'ordre original du jeu n'est pas revendiqué.
- Le texte propriétaire est lu depuis `splash/loading/banner.txt` du cache
  privé. Le littéral n'est pas dans le dépôt et aucune valeur de repli n'est
  affichée si le sidecar manque.

## Sources et inconnues à intégrer

- `FUN_00492a4c` accumule les deltas dans `UI+0xcd0`, avec un delta maximal de
  200 par frame. `UI+0x11f18` vaut 1 dans les écritures trouvées en
  `FUN_004a5bb0` et `FUN_0052f40c`.
- Le dump ne montre aucune conversion de `UI+0xcd0` en `ProgressBar` `0..100`.
  `classes2.dex` contient bien des setters `ProgressBar.setProgress`, mais le
  champ consommé n'est pas relié à cette accumulation. La progression Linux
  `min(elapsed, 200) → 0..100` est une hypothèse explicitement non native.
- `loadingbg.xml` ne déclare ni `ImageView` ni `scaleType`; la hauteur de barre
  est `wrap_content`. L'échelle du fond, le nine-patch et la hauteur exacte
  restent à confirmer.
- Propositions : étendre U014 (ressources, échelle, hauteur, mapping/fin de
  barre), U017 (clé et traductions du texte observé), U024 (police Android),
  U026 (séparer fermeture native et minimum Linux de 1 000 ms). U028 reste
  ouvert pour le lien réel vers P55.

## Vérifications et limites

- `cargo test --locked -p reborn-app` : 116 tests réussis.
- `cargo test --locked -p reborn-import` : 11 tests réussis (6 unitaires,
  5 d'intégration), dont l'acceptation du cache déjà importé.
- Le cache privé contient les ressources extraites et le sidecar du texte ;
  aucun asset, `.LANG` ni texte propriétaire n'est versionné.
- Pas de capture, comparaison visuelle ou essai propriétaire dans cette
  tranche. Le jalon reste à faire juger manuellement.