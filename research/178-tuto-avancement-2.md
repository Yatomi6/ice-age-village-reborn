# Niveau 2 · de Breeding1 à Placement1
Dans 0071eae8, 006c5e90 résout la définition par le nom du statut (+0x38).
Le porteur (+0x104) correspond à l’acteur (+0x340). Le test +0x52 vise le statut.
21_003, modes 2 et 1 (test de tutorial.rs) : Placement1 exige niveau 2 et Breeding1 terminée.
21_004 ([23](23-quest-rewards.md)) : achat du bébé (10), puis installation (11).

004951e8 → 0062c6fc → 005f1edc règle la page des offres, 0050bf6c (32/33 hex.) consulte la sélection.
004e7784 traite la sortie de P11. Les événements 00670858 et 00709fec alimentent 006c6428.
006c70fc marque +0x90 au seuil, puis sous conditions +0x51 (006cb6ac), distinct de +0x52.
006c9af0 teste 006ca0c0 puis appelle 006ca48c (activation +0x50, réouverture +0x52 à zéro).

IceAgeQuestStatuses est lu par save::parse_quests et QuestLog::with_statuses (drapeaux 24..27).
Aucun compteur d’en-tête IceAgeMap établi. Le panneau P8 initialise séparément ses compteurs.
21_004 local et loading/quest.rs:536–555 : types 10/11, c=1, d=e=0, f0=2, cible par nom.
006c6428 compare en mode 2 (+0x88 haut) et plafonne à +0x7c. Le moteur utilisait c comme mode et e comme seuil.
