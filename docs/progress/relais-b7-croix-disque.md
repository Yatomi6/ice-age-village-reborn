# B7 — Découpe du bouton de P19

Suite de [240, §8](../../research/240-b7-croix-2.md). Dans cette branche, 5
et 82 étaient encore dessinées deux fois. Elles restent chargées mais passent
uniquement à la fin de P19. Le masque de 18 unités fourni pour B7 s'applique
aux deux états de la fiche 5. La cible de clic reste celle de l'anneau.

Sur la ligne centrale de l'image 63 × 65 de 28_002, l'alpha est nul de
x = 15 à 48 et partiel de part et d'autre. Le seul masque de 18 unités
laissait voir le fond à travers ce bord. Le disque inscrit dans le FillRect
initial de 28_000 (frames 12 et 32) fournit la couleur sous le bord.
C'est une méthode de composition du client. Le mécanisme natif reste inconnu.

## Vérification

Depuis le worktree, avec un affichage et le cache privé, lancer

```bash
REBORN_P55_LANG=1 REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh \
REBORN_TEST_CAPTURE="$(mktemp --suffix=.png)" \
bash tools/agent.sh env cargo test --locked -p reborn-app market_capture -- --ignored --nocapture
```

Ajouter `REBORN_TEST_PRESSED=1` pour simuler l'appui. Comparaison à 1914 × 1048
avec SHOP du 30 décembre à 17 h 29 min 27 s. Sur fond noir de contrôle,
les quatre coins rouges disparaissent et l'appui éclaircit le disque.
La croix blanche a une largeur comparable à celle de SHOP. L'anneau mesure
environ 98 px contre 130 px dans SHOP. Son facteur d'échelle reste à établir.
Aucun changement de position, d'échelle ni de traitement du clic.
Essai propriétaire en attente.

## Correction après essai du propriétaire — jonction avec le cadre

Le croissant de fond provenait de l'échelle de la fiche 82. Vérification
du dump à 006e1844, branche 006e1e80 et appel 00795324, et de la
[table des feuilles](../../research/117-p6-croix.md). En profil standard,
28_002 reçoit le facteur HD 1,33. La croix 28_000 et le cadre 36_002
restent à 1. Le rayon du masque est exprimé dans les unités de l'anneau.
Le test de clic convertit le point dans le même repère.

Les deux captures de contrôle ci-dessus montrent désormais un anneau
d'environ 130 px qui rejoint le haut et le côté droit du cadre, comme dans
SHOP. Le test graphique vérifie les deux raccords sur fond noir et la cible
de clic. La bordure intérieure est légèrement plus sombre à droite.
