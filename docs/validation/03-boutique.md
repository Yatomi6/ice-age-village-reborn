# Checklist — boutique / Stuff

Source : [research/30-interface-1to1.md](../../research/30-interface-1to1.md)
§4, §7 ; capture V3 `client/03-boutique.png` (locale).

## Écrans attendus

- [ ] **Boutique / Stuff** avec onglets de catégories.
- [ ] **Fiche objet** (nom, description, prix, verrouillage, info).
- [ ] **Confirmation d'achat** et **vente/rangement**.
- [ ] **Stock / devises** (pièces, glands, VIP).

## Éléments d'interface

- [ ] Onglets des 9 catégories `Mainstore_category_*` : décoration, spécial,
      nouveautés, animaux, attractions, amis, habitats, holiday/soccer, VIP
      (§4, section 0–8).
- [ ] Grille/liste d'objets avec icône, nom localisé, prix (pièces/glands) et
      état verrouillé/débloqué.
- [ ] Sélection d'un objet : fiche détail, état de solde, bouton d'achat.
- [ ] Objet verrouillé : cadenas et prix/condition lisibles.
- [ ] Textes tronqués/retournés à la ligne dans la zone du panneau (écart P1
      V3 : noms coupés hors panneau, identifiant brut `ani_*`).
- [ ] Aucun libellé de diagnostic/débug.

## Clés `.LANG`

- `Mainstore_category_*` (9 clés, §4 ; confiance élevée sur l'existence).
- Noms/descriptions d'éléments via `21_001` (`ElementName_*`) et `21_002`.
- Messages de verrouillage (`sfx_shop_object_locked`) : clé à confirmer par
  l'écran (aucune clé dédiée listée dans recherche/30 §4).
- Boutons génériques de confirmation/annulation : clés de menu (`Main*`),
  à confirmer.

## Tables et sons

- Tables : `21_002` (621 entrées : prix, catégorie, id ; `FUN_006681ac`,
  recherche/24), `21_001` (768 éléments), `21_003` (décorations/bâtiments),
  `21_019` (devises), `21_009`. Confiance élevée.
- Sons (xréfs élevées, contexte moyen) :
  - `sfx_ui_open` / `sfx_ui_close` à l'ouverture/fermeture ;
  - `sfx_ia_shop_info_button` (`FUN_004dbb44`, `FUN_004db668`) ;
  - `sfx_shop_object_locked` (`FUN_004d1da8`, `FUN_004e2bd0`) ;
  - `sfx_shop_object_buy` (`0x488d40`) et `sfx_ui_buy` (31 sites) ;
  - `sfx_ui_sell` (`FUN_006f1a90`), `sfx_put_away` (`0x4de860`) ;
  - `sfx_ui_denied` (fonds insuffisants/prérequis) ;
  - `sfx_ui_select` sur sélection ; `sfx_ui_back` au retour.

## Transitions

- [ ] Ouverture/fermeture du panneau : `sfx_ui_open`/`sfx_ui_close`,
      animation à relever par capture vidéo (aucune durée dans le binaire).
- [ ] Changement d'onglet : état sélectionné, son `sfx_ui_select` à confirmer.
- [ ] Retour : empilement de panneaux conforme à `FUN_0049e844`
      (`sfx_ui_back`, `sfx_ui_denied` si bloquant).

## Actions de test

| Action | Effet attendu |
|---|---|
| Ouvrir la boutique | panneau avec catégories, `sfx_ui_open` |
| Parcourir les onglets | contenu et sélection mis à jour |
| Sélectionner un objet achetable | fiche, prix effectif, `sfx_ui_select` |
| Acheter avec solde suffisant | débit, pose/inventaire, `sfx_shop_object_buy`/`sfx_ui_buy` |
| Acheter sans solde | refus, `sfx_ui_denied`, aucun débit |
| Objet verrouillé | `sfx_shop_object_locked`, achat bloqué |
| Vendre/ranger | `sfx_ui_sell`/`sfx_put_away`, solde crédité |
| Fermer/retour | `sfx_ui_close`/`sfx_ui_back` |

## Scénario H2

```json
{
  "name": "boutique_tab_animaux",
  "original": "orig/03-boutique-animaux.png",
  "reborn": "client/03-boutique-animaux.png",
  "threshold": 0, "max_diff_ratio": 0.0
}
```

Créer un scénario par onglet capturable et un pour la fiche objet.

## Critères de réussite

- [ ] Paires original/Reborn de même résolution ; seuil strict passe (ou
      relâchement justifié).
- [ ] Les 9 catégories présentes et nommées par `.LANG`.
- [ ] Prix affichés alignés sur `21_002` (via la façade économique).
- [ ] Sons d'ouverture, info, verrou, achat, vente, refus vérifiés au journal.
- [ ] Plus de texte coupé hors panneau ni d'identifiant brut (écarts P1 V3).

## Limites et points à confirmer

- Le client V3 n'affiche qu'un panneau latéral défilant pilote `P` ; pas
  d'onglets de catégories (écart P0 V3). Checklist destinée à être exécutée
  après R3 ou après ajout des onglets.
- Positions/tailles natives de la grille et des onglets inconnues
  (recherche/30 §2).
- Déclencheurs exacts des sons de boutique déduits des xréfs.
