# Relais · tuto-achat-bebe-3 (P30, prix ajusté, adoption)

Suite de [relais -2](relais-tuto-achat-bebe-2.md). Sources :
[212](../../research/212-tuto-achat-bebe-3.md).

## Ce qui est établi et implémenté

- **P30** (`0x1e`, table `19_030`, 50 fiches) : `companion::NurseryPanel`
  charge les 28 fiches type 1 (25 images + 3 frames vides `24_004` 495) et
  les peint par indice croissant à la position `005536bc` (maskes `word[26]`
  et `word[28]`). `hud.rs` l'affiche en `guide6 == GUIDE6_P30` (profil
  market) ; journal `P30 : 19_030 chargé ...`. Les 22 fiches type 7
  (textes dynamiques) ne sont pas peintes (U039).
- **Prix** : `0049ab18` (état `+0xec` 1/2/3 → clé 798/799/800 de `21_000`)
  puis `0049ac34` : même prix que P6 (`FirstFamily::prices()[1]`). Helper
  `companion::discount_key` / `price_after_discount` testé.
- **Adoption** : clic P30 fiche 5 (`006fad18` état 5) → `adopt_baby` :
  vérifie le solde (`008087d0`), appelle `QuestLog::adopt` → `Nursery::adopt`
  (premier emplacement libre état 1, recherche 22) + événement 10, débite le
  solde de la barre (`nursery_spent`) et journalise
  `Tutoriel 6 : adoption validée (00670858) : ani_sloth emplacement 0, ...`.
  Puis `guide6 = 0` : la partie reprend.
- **Confirmation** : `004e2fc8` n'est pas une confirmation avant achat ; la
  chaîne `MessageCashConfirmYes/Cancel` + `MessageBreedingMenu_Full/Full2`
  est le dialogue d'échec (solde insuffisant ou nurserie pleine).

## Ce qui reste (blocage exact)

1. **Fiches type 7 de P30** : textes/prix/noms des 3 nids (22 lignes).
2. **Dialogue d'échec** `004e2fc8` : solde insuffisant (`004da2e0`) ou
   nurserie pleine (`MessageBreedingMenu_Full/Full2`) non rendu.
3. **États 6 à 10 du guidage** (vtable 01932dd0, `016731e0` : 006fa978,
   006fa984, 006fab60, 006fa87c) non décodés : `guide6` passe à 0 après
   l'adoption.
4. **Valeurs d'adoption** : `baby_id` (`00825060`) mis à 0, nid
   `+0xec/+0xf0` mis à -1 (U039).
5. **Branche `00589bd4`** / libellé `Buy` vs `ani_sloth` (U040) et croix P6
   en guide (fiche 0) : inchangés.
6. Le dialogue `004e2fc8` plein (`+0x17be`) et `00671f6c`
   (`MessageBreedingMenu_AskInstant`) non relus.

## Besoin `reborn-core` (interdit à ce lot)

Aucun nouveau : `Nursery::adopt`, `QuestLog::adopt`, `FirstFamily::prices`
et `coins` suffisent. Il manque un moyen de débiter des pièces hors
`FirstFamily` (le HUD tient `nursery_spent`) et de générer `baby_id`.

## Entrées UNKNOWNS pour l'intégrateur

- U039 (reprend le relais -2) · Tutoriel 6 : fiches type 7 de P30, dialogue
  d'échec `004e2fc8`, états 6–10 du guidage, `baby_id`/nid `+0xec/+0xf0`
  de l'adoption.
- U040 (inchangée) · Branche `00573104` `+0xec` 2/3, libellé `00589bd4`
  (`Buy` vs `ani_sloth`), croix P6 fiche 0 en guide.
- U041 (inchangée) · `004cc148` écrit `+0x294 = 3` sur l'objet `00457600`.

## Contrôles

- `cargo test --locked -p reborn-app loading::` : 140 réussis, 0 échec,
  2 ignorés.
- `./dev check` lancé une seule fois en fin de lot (voir réponse).
- Vérifié sur le cache local (hors dépôt) : `19_030` donne 25 images
  valides + 3 frames vides ; fiche 5 = `28_001` frame 9 en (372, 377),
  bornes `(-107, -154, 214×308)`. Je n'ai pas pu ouvrir la fenêtre
  (xvfb-run absent du PATH).

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
