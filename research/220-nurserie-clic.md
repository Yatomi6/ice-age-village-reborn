# 220 — Nurserie du tutoriel 6, correction du premier essai
004e2368 ouvre P30 puis teste 006704f8 et 00670738 (résultat inversé à 004e2700) : sans nid correspondant, 004e2fc8 → 00670858 avant tout clic P30.
0066f1c8 : durée non écoulée → état 2, callback 00675510 → 00671f6c(0) ; [73](73-panneau-p30.md) §4–5 : 36_003 frame 2, nom localisé, action Instant.
016731e0[4] = 006fa868 → 006f87e0 : flèche direction 2 en (005450f0(P30,5,2)+15, Y5), filtre 006fad18. 00671f6c demande confirmation puis émet 0x13.
006fa868 ne donne pas de texte à 006f6804. 006fa984 et 006fab60 concernent les devises. Réplique de Sid à identifier, sans texte de substitution. P3, coût et rappel détaillés dans le [relais](../docs/progress/relais-nurserie-clic.md) (00671f6c, 006f4ae8, 00672b88).
