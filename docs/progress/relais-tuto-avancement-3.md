# Tranche 1 ouverte · avancement 3

[Constats](../../research/180-tuto-avancement-3.md). Travail local sans fusion ni envoi.
Zones de fusion dans hud.rs : champs de P0, chargement des tables et de l’espèce,
update, release_exit, show_quest et clic P24 dans release_at. Dans quest.rs :
accept_offer, successor, Panel::load, TaskList::load et tests. Dans quests.rs :
QuestLog::from_definitions partage la construction des index avec les tests.

P24 accepte la définition de la bulle. P8 relit ses compteurs à chaque dessin.
La pose initiale appelle on_placed avant toute quête active. Elle ne valide rien.
Le test client passe par QuestLog::adopt et Nursery::adopt, vérifie les refus et
relit le calcul de P8. L’installation (11) est encore injectée directement en test.
Simulation::adopt partage cette opération. Simulation::placed ne signale plus
une installation de bébé lors d’un achat ou d’une pose générique sur la grille.
Zones de fusion supplémentaires dans quests.rs, simulation.rs et le dessin de P8.
Panneau fermé, update vérifie la fin de la quête affichée, le niveau,
la dépendance explicite et l’unicité avant ensure_active_status et la nouvelle bulle.
Contrôle graphique de P8 isolé en anglais et en français, sans comparaison avec
le jeu original. Le titre et la croix présentent encore un décalage sur le fond.
Aucune sauvegarde nouvelle. Essai propriétaire requis.

## Bouton de la première tâche

006ce860 et 006cd734, fiches 19 et 20. Le bouton localisé de la tâche 10 renvoie
au village par la branche particulière de Breeding1 (004e6018). Le clic ne paie
rien. 006cddc0 exclut le bouton de la tâche 11 du paresseux. Voir la note 180.
Zones de fusion dans quest.rs : Objective, TaskList, Panel et tests. Dans hud.rs :
show_quest transmet le modèle et release_at traite le bouton avant la fermeture.
Le test graphique charge le cache, dessine les deux versions de P8 et injecte le
relâchement du bouton dans le HUD. Il ne rejoue pas le démarrage.

## U038 à compléter par l’intégrateur

- Identifier la commande dans le village qui suit le retour depuis P8.
- Relier les succès d’adoption, d’installation et de collecte au journal de P0.
  Le HUD ne reçoit aujourd’hui aucun de ces succès. Aucun déclenchement sur minuterie.
- Vérifier la récompense, +0x51/+0x52, les gardes de 006ca0c0 et le porteur suivant.
  P24 ne compose encore que le profil acteur 0. Le journal est limité à la session.

## U010 · sortie de nurserie

La capture vide (recherche 22) décrit le slot initial. Il manque la construction
de Baby à partir de la sélection, la validation du prix et le transfert confirmé
dans la famille. Aucun délai ou code d’action supposé. Aucun appel client à adopt.

## Interventions à prévoir

Dans village.rs, remonter la collecte confirmée avec espèce et montant réels.
Dans le contrôleur du village, transmettre adoption et installation réussies de la simulation.
Vérifier le guidage du joueur après 004e6018, avant ouverture de la nurserie.

## Questions au propriétaire

1. Après acceptation dans P24, quel bouton de P8 mène à l'achat du bébé ?
2. Après achat, où apparaît le premier compteur validé ?
3. Après installation, quel panneau apparaît en premier et après quel délai ?
4. Après la récompense, qui porte la prochaine bulle ?

## Contrôles

- `cargo test --locked -p reborn-core quests` réussi (15).
- `cargo test --locked -p reborn-core quest_grid` réussi (1).
- `cargo test --locked -p reborn-app quest` réussi (8 tests sans cache).
- Test graphique privé réussi avec la commande suivante.

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh cargo test --locked -p reborn-app go_to_private_cache -- --ignored
```

- `./dev check` réussi après la reprise, avec avertissements et 85 tests Python réussis.

Au niveau 2, ouvrir la bulle, accepter P24 et vérifier les deux objectifs de P8.
Cliquer sur la commande orange du premier objectif. P8 se ferme et les deux compteurs restent à zéro sans action de nurserie.

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
