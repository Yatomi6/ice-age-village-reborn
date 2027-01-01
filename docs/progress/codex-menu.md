# Menu du village libre

[Sources et rappels](../../research/257-menu.md) · [Limites U061 à U064](../../UNKNOWNS.md)

En village libre, ouvrir le tiroir puis toucher le libellé 98 du bouton 91.
P12 intercepte les entrées du village. La croix et Retour arrière remontent
jusqu'au village. Les horloges continuent. La consigne Boutique conserve
l'exclusivité pendant le guidage.

- P16 donne accès au son et aux effets (46), aux notifications (35),
  à la langue (27) et aux alertes (112). Réglages de session uniquement.
  Le changement de langue couvre le menu, P0 et les quêtes pour les neuf
  langues de l'atlas latin et cyrillique.
- P25 donne accès aux quatre catégories de P26 et au contact P108.
  P34 présente les crédits. Les services externes restent inactifs.
- Seul le profil neuf est couvert. Deux boutons restent sans texte en
  français. Le gris des commandes indisponibles reste à établir.

## Contrôles dans le worktree

- `cargo test --locked -p reborn-app` donne 218 succès et 9 tests ignorés.
- `REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh` sur écran
  virtuel 1280 × 720. Pendant le guidage, Options reste bloqué et Boutique
  ouvre P19.
- `REBORN_P55_LANG=1 REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh REBORN_TEST_CAPTURE=/tmp/cmenu cargo test --locked -p reborn-app menu_capture -- --ignored`
  passe sur le cache local. Village libre préparé par le test, parcours des
  dix panneaux, treize captures privées dans /tmp/cmenu, dont quatre pour P26.
  Vérification visuelle contre les tables et les branches du binaire.
  Comparaison avec des captures de l'original et essai propriétaire encore à faire.
