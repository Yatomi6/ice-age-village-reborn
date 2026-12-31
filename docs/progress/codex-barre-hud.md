# Tranche 1 — Barre supérieure de P0, 31 décembre

[Sources et déchiffrage des branches ARM64](../../research/249-hud-composition.md).
Le nom saisi ou localisé est dessiné une fois dans la fiche 10. Niveau
dans 16, raccord et ombre dans 68, anneau dans 95. La variante sans VIP
est celle de la référence. La sélection dynamique des variantes, les
transitions XP et les offres horaires ne sont pas traitées.

## Contrôle privé

Test ignoré `hud_barre_capture`, niveau 2, étape Exhausted, sur écran
virtuel Xvnc local. Commande depuis le worktree avec DISPLAY déjà réglé
et une destination privée hors dépôt.

```bash
REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh REBORN_TEST_CAPTURE=/tmp/hud-test.png \
REBORN_TEST_W=1914 REBORN_TEST_H=1048 bash tools/agent.sh env cargo test --locked -p reborn-app hud_barre_capture -- --ignored --nocapture
bash tools/agent.sh env ./dev check
```

- 1914 × 1048, découpe de comparaison 1455 × 110 à x = 179 pour
  aligner le bord gauche avec la référence. Cet offset ne figure pas
  dans le rendu. Anneau et boutons à environ 1–2 px près. Le titre
  débute au même endroit et finit environ 10 px plus loin. Soldes du
  profil local. L'ombre de la texture se confond avec le fond noir du test.
- 1280 × 720, le bord gauche de la barre passe d'environ 10 à 107 px.
  Les champs et leurs textes se déplacent ensemble.
- 1455 × 1048 comme fenêtre entière, delta −36 u, étoile partiellement
  coupée. Le recadrage de référence ne prouve pas la taille du canevas.
  Aucun bornage ajouté sans source.

Pour l'intégrateur, réviser U059 (translation du parent 103, aucun
étirement) et U060 (titre visible, métrique à affiner) dans les fichiers
partagés. Comparaison en jeu et validation propriétaire à faire.
L'autre branche hud-barre-superieure-4 commente l'ancien calcul en
omettant le parent. Le test de renommage de codex-renommage est distinct.

Vérifications réussies sur cette branche avec `./dev check` et les trois formats de capture ci-dessus.
