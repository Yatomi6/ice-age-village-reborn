# Relais boutique-refonte — tranche 1 ouverte

Branche `agent/boutique-refonte`. [Audit 103](../../research/103-boutique-refonte.md).
Livraison partielle limitée au retrait d’une hypothèse dans le client.

| Écart | État et limites |
|---|---|
| B1 | Retrait des six libellés, du calcul de sélection inutilisé et des exigences de chargement associées. La note 92 ne rattache le lecteur cité qu’à 173. Le client ne dessine désormais aucun libellé de catégorie dans ce diagnostic. Rôle de 84 à 89, liste visible, ordre, positions, état sélectionné et glissement à établir. |
| B3 | Ouvert, U032. Aucun lecteur de solde identifié. La preuve du prix ne suffit pas à placer les soldes. Aucune dépense effectuée ni testée. |
| B5 | Ouvert, U033. Condition et ancrage du marqueur inconnus. Le bouton au repos reste le seul état dessiné. |
| B6 | Ouvert, U033. Transmission de l’appui sous filtre, verso, statistiques et retour non vérifiés. |

B2 hors périmètre. Aucun nouveau désassemblage ni contrôle d’empreinte.
La provenance rapportée dans la note 84 concerne sa bibliothèque de travail.
Aucun contrôle visuel, aucune interaction et aucune capture. Seul le
propriétaire juge le rendu.

## Contrôles effectués

```bash
git status -sb
git branch --show-current
./dev doctor
git diff --check
rustfmt --edition 2021 --check crates/reborn-app/src/loading/market.rs
python3 tools/infra/guard.py
./dev check
timeout 15s env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Doctor, formatage, garde et contrôle complet réussis avec avertissements de
compilation. Le lancement borné s’est arrêté à la limite de temps (124),
sans erreur applicative sur la sortie du terminal. Ce test ne prouve pas
que le panneau a été atteint. Pour l’essai propriétaire, reprendre la
dernière commande sans `timeout 15s env`.

## Texte proposé à l’intégrateur

Pour le tableau de bord et PROGRESS, remplacer l’affirmation sur les six
onglets par « P19 : retrait des six libellés dont l’affectation aux fiches
84 à 89 était supposée. Catégories visibles et sélection à établir (note 103). »

Pour UNKNOWNS, conserver U017 et U031 à U033 ouvertes. Ligne proposée
(numéro à attribuer par l’intégrateur) :

| ID | Domaine | Question | Preuve attendue | État |
|---|---|---|---|---|
| Uxxx | Boutique P19 / catégories B1 | Rôle des fiches 84 à 89 et lien avec 173, nombre et ordre des catégories visibles sur profil neuf, libellés, géométrie, sélection et défilement. | Correspondance entre chaque fiche et son lecteur visible sur le chemin du tutoriel, au repos et au glissement. Voir [103](../../research/103-boutique-refonte.md). | ouvert |
