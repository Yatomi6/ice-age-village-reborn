# Tranche 1 ouverte · tâches de reproduction

[Décodage](../../research/178-tuto-avancement-2.md). Base effective 7b0a532.
QuestLog utilise le mode f0 et le seuil c pour la forme vérifiée des événements
10 et 11 déjà émis par simulation.rs. Le test synthétique vérifie la mauvaise
espèce, l’achat, sa répétition, l’installation et les deux drapeaux.
`cargo test --locked -p reborn-core` réussi. Contrôle final par `./dev check`.

## U038 à compléter par l’intégrateur

P8 affiche encore ses valeurs initiales. Relier l’acceptation, les actions
réelles et la relecture des statuts au client. Vérifier le passage de +0x51
à +0x52 et les gardes de 006ca0c0 avant de présenter Placement1.
Le choix actuel de la première définition sans statut par pick_active ne
prouve aucune ouverture. Aucun changement de la file 006f9fc8.
Pas de validation visuelle. Pour comparer à l’original, relever dans cet ordre :

1. Après acceptation dans P24, quel bouton de P8 mène à l’achat du bébé ?
2. Après achat, où apparaît le premier compteur validé ?
3. Après installation, quel panneau apparaît en premier et après quel délai ?
4. Après la récompense, qui porte la prochaine bulle ?

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
