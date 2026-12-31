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

- U039 — Identifier la clé et le déclencheur de la consigne de Sid. 006f87e0 ne commande que la flèche. Aucune réplique ajoutée. Décoder P3 pour 00671f6c, le coût et la suite du guide. La fiche 5 journalise la demande et laisse P30 ouvert. Restent minuterie, compteurs, dialogues de refus, contrôle des positions et comparaison visuelle.
- U040 — P6 sans nid utilise MessageContextButtonComplete (00589bd4 → 0059f140 → 005ae524 → 005b990c → 005b999c, 016609ff). Autres états et croix à vérifier.
