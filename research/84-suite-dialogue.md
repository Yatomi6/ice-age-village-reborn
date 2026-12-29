# 84 — Boutique, portefeuille et deuxième dialogue

## Provenance

La bibliothèque ARM64 de travail a la même empreinte SHA-256 que celle
de iav-offline et iav-orig-resign (voir la fiche de reprise pour le SHA).
Les variantes mod-v2 et xp100 diffèrent à l'entrée du portefeuille.
Dans le fichier de travail, 0070a610–0070a630 lit la devise et le prix
puis transmet son opposé à 008085cc. 008085e8 conserve le delta signé,
00808628 l'ajoute, 0080862c–00808658 bornent le solde et 008086c4
l'écrit. L'augmentation observée dans la version modifiée sous Waydroid
ne justifie aucun crédit dans le moteur. Les captures privées servent
à contrôler la composition uniquement. Aucune attribution de la version
installée à un APK précis.

## P19 et suite

Sur la version modifiée en paysage, la carte ciblée est visible en tête.
L'information retourne la carte, le prix ouvre la proposition, la coche
pose l'habitat. Après le compagnon, on observe le niveau 2 puis P55.
La file Habitat/Animal ne démontre donc pas une fin du tutoriel. La
nurserie apparaît plus tard. Ni le déclencheur du niveau ni les conditions
de cette transition ne sont déduits des captures.

Dans 004e7784, références Ghidra 004e78a4, 004e7a70, 004e7c60,
004e7e54, 004e8044, 004e8238 et adresse de chaîne 0165e02a pour la
dernière entrée. Les clés Dialog_NewStoryDialog_2 ont pour suffixes
1, 2, 3, 4, 6, 7, 8. La clé 5 existe en langue mais est absente de
ce bloc. Les sept appels 006f36cc de 004e79c4 à 004e8574 passent le
type 4, le fond 303 et alternent les champs de pile +18 et +28
de 1 à 0 en commençant à droite, avec le même panneau que [78](78-dialogue-p55.md).
Le bloc est identique dans les quatre bibliothèques ARM64 comparées.
Les cinq premières répliques ont un contrôle visuel privé. Les deux
dernières sont identifiées statiquement. Le diagnostic isole la file,
sans lancer la caméra de première ouverture ni simuler la suite (U030).
