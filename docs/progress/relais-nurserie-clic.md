# Nurserie du guide 6

Le [relevé corrigé](../../research/220-nurserie-clic.md) remplace l’interprétation du premier test. Le clic P6/3 réserve et paie le premier nid avant le dessin de P30. La fiche 5 demande ensuite la finition instantanée. Le zéro de Nursery::adopt est ambigu, le dessin représente uniquement le premier instant d’incubation du guide. 0066f1c8 masque la fiche 11 du nid déverrouillé et les fiches 47 à 49 hors branche libre.

## Vérification

Le test graphique privé part de P6 après simulation des deux achats. Il injecte un clic P6/3, vérifie le premier nid et le débit, dessine P30, puis clique au centre du bouton en (372,501) sans nouveau débit. Journal obtenu avant le clic P30 :

```text
Tutoriel 6 : adoption validée (00670858) : ani_sloth emplacement 0, prix 1000, solde 2000.
```

```bash
bash tools/agent.sh env env REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 cargo test --locked -p reborn-app probe_nursery -- --ignored --nocapture
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

## À reprendre

- U039 — Identifier la clé et le déclencheur de la consigne de Sid. 006f87e0 ne commande que la flèche. Aucune réplique ajoutée. P3 est désormais affichée après la fiche 5. Reste à vérifier le prédicat de gratuité sur appareil, la typographie de P3 et les transitions du moteur après validation. Le client montre le nid prêt, mais le moteur ne persiste pas encore cet état et le clic de pose reste à décoder. Restent minuterie, compteurs, dialogues de refus, contrôle des positions et comparaison visuelle.
- U040 — P6 sans nid utilise MessageContextButtonComplete (00589bd4 → 0059f140 → 005ae524 → 005b990c → 005b999c, 016609ff). Autres états et croix à vérifier.

## Confirmation de finition, reprise

00671f6c demande MessageBreedingMenu_AskInstant, MessageCashConfirmYes et MainWait_Button pour 0081de64 vrai. Guide neuf seulement, 004e5130 (Breeding1 → 6, +ab9), 006f8930 (+a31), coût nul si ces trois conditions sont réunies. 006f36cc → 006f4858 (+7c = 1) → 006f4ae8 active P3/3,6,7 et masque 18,19. 006f8744 pointe 7 à X+40. 005190d8 → 00672b88 force l’état 5 et actualise 0066f1c8. 0056df28 et 0056dfc0 donnent alors la frame 3 et Button_Place. Le guide autorise ensuite P30/5 (0167320c). Le dialogue se superpose au Sid du décor, sans ajouter de réplique.

Le test privé vérifie aussi le refus de P3/6, la confirmation P3/7 et le dessin final sans nouveau débit. Échelle 006e1844 pour /30 index 3 et /28 index 2, déplacements des parents 005536bc. Aucun texte de dialogue extérieur au cache. Comparaison à l’original encore attendue.
