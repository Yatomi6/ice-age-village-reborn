# Relais du clic dans la nurserie

[Sources et mesure](../../research/220-nurserie-clic.md). Sonde temporaire Macroquad avec le cache français, après simulation des deux achats et entrée forcée dans le guide P30. Clic logique injecté dans release_at, sans parcours souris complet. Centre de la fiche 5 et centre du bouton reconnus, zone conservée selon 0055e1c8.

```text
release_at P30 5
Tutoriel 6 : adoption validée (00670858) : ani_sloth emplacement 0, prix 1000, solde 2000.
```

P6 utilise la clé Complete hors nid correspondant. P30 affiche le titre, le nid libre et les trois actions. Voir [73](../../research/73-panneau-p30.md) §5 pour les conditions, notamment le nom du bébé réservé au nid renseigné. Les clés 798 à 800 ajustent le coût de l’adoption, sans établir de prix par nid.

- U039 à compléter par l’intégrateur. Confirmer la correspondance des états +0xc0 et +0x2c pour les actions du profil neuf, la palette et les ancres. Restent les compteurs, messages conditionnels, prix éventuels, nids occupés et dialogues de refus 004e2fc8. Le refus ne bloque pas cet essai.
- U040 partiellement résolu pour P6 sans nid. Autres états et croix en guide à vérifier.

Tests avec cargo test --locked -p reborn-app loading:: (151 réussis, deux ignorés), puis ./dev check (succès avec avertissements). Comparaison visuelle et essai propriétaire encore attendus.

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
