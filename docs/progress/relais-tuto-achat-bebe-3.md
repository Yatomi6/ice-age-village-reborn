# Relais · tuto-achat-bebe-3 (P30, prix ajusté, confirmation, adoption)

Suite de [relais -2](relais-tuto-achat-bebe-2.md). Sources :
[212](../../research/212-tuto-achat-bebe-3.md). Lot arrêté à mi-fenêtre
(budget de 20 appels) : décodage du blocage + helper de remise commités,
P30 / confirmation / adoption restent à implémenter.

## Ce qui est établi et commité

- `004cc148` : ouvre P30 (`0x1e`) par `00497640(UI, 0x1e, 0, 1)`, applique
  `006fada8(0xf)`, remet `+0x1dc` et `+0x1200c` à 0 si `0x1200b` est nul,
  puis `00457600()+0x294 = 3`. Table `19_030` présente dans le cache
  (2 384 octets, première fiche `type 1`, `n = 25`).
- Prix ajusté `0049ab18(ui, +0xec, &prix)` : clé 798 (`0x31e`) pour 1,
  799 pour 2, 800 pour 3 ; `prix -= (int)((valeur*0.01) * prix)`. Helper
  `companion::discount_key` / `price_after_discount` ajouté avec test
  `price_discount_follows_the_selection_state`. Le prix affiché n'est pas
  encore changé : la valeur des clés 798/799/800 n'est pas décodée.
- Adoption `00670858(ui, index, nom, cout, action)` : premier emplacement
  libre des 3 (`+0xc0 + i*4 == 1`), `+0x90 = cout`, `+0x9c = action`,
  mémorise nid `+0xec/+0xf0`, décrémente `+0xb4`, appelle
  `006c6428(..., 10, 1, 1, nom, ...)`.

## Ce qui reste (blocage exact)

1. **P30** : charger et dessiner `19_030` (50 fiches, fiche 5 ; mêmes
   mécanismes que P6 : `cost`, ancres, frames) ; `006fad18` exige P30
   fiche 5 en état 5.
2. **Prix ajusté** : lire les clés 798/799/800 (config `00643000` /
   `0067cd78`) et passer le prix P6/P30 dans `price_after_discount`.
3. **Confirmation** `004e2fc8` : relire les 269 lignes (oui →
   `0049ab18` + achat ; non → `004bcc38`), chaînes `MessageCashConfirmYes`
   / `Cancel`, `MessageBreedingMenu_Full` / `Full2`, sons `sfx_ui_select` /
   `sfx_ui_denied`.
4. **Adoption** : brancher `00670858` après confirmation ; afficher le
   compteur/état HUD (événement 10) pour que l'achat se voie.
5. **Branche `00589bd4`** autour de `00670618` (nids / état 4) :
   confirmer le libellé (`Buy` plutôt que `ani_sloth`).
6. **Croix P6** (fiche 0) en guide : relire ce que fait le binaire
   (fermeture) au lieu du refus actuel.

## Besoin `reborn-core` (interdit à ce lot)

État/nom des nids (`00643ad8`, états 2/3/4), espèce et `+0xec` de l'habitat,
solde, prix ajusté (clés 798/799/800), résultat d'adoption (`Baby`,
emplacement parmi 3, coût, action, événement de journal).

## Entrées UNKNOWNS pour l'intégrateur

- U039 (reprend le relais -2) · Tutoriel 6 après P6 fiche 3 : rendu P30
  (`19_030`, fiche 5), valeurs des clés de remise 798/799/800, confirmation
  `004e2fc8` (oui/non), adoption `00670858` et journal HUD non implémentés.
- U040 (inchangée) · Branche `00573104` `+0xec` 2/3 et libellé `00589bd4`.
- U041 (nouvelle) · `004cc148` écrit `+0x294 = 3` sur l'objet `00457600` ;
  effet de ce champ non décodé.

## Essai

Voir la réponse du lot : le clic P6 fiche 3 journalise toujours la demande
P30 et P30 n'est pas encore affiché.

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
