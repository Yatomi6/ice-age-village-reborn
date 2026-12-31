# Tranche 1 — nom du village, 31 décembre

[Sources et format du profil](../../research/243-renommage-village.md).
Clavier prérempli, retour arrière jusqu’au champ vide, limite de 15 unités
UTF-16, Entrée ou clic sur la fiche 6, annulation par la fiche 1. Le texte
vide ou identique au libellé conserve le défaut localisé.

Avec `REBORN_SAVE_ON=1`, seul le nom est repris. Le client lit le profil
binaire v38 `IceAgePlayerVO` voisin de `REBORN_SAVE` (par défaut
`~/iav-save/IceAgeMap`). Un nom présent évite le panneau. Le client réécrit
atomiquement un profil sans nom à la confirmation et conserve les autres
champs. Il ne crée pas de profil absent et ne remplace pas un profil de
version inconnue. Le journal signale alors le fonctionnement en mémoire.
Sans activation, pas d’accès à la sauvegarde.

## Vérifications

- `bash tools/agent.sh env ./dev check` sans cache.
- Sous Xvnc privé, `REBORN_SAVE_ON=0 REBORN_P55_LANG=1 REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh REBORN_TEST_CAPTURE=/tmp/panneau.png bash tools/agent.sh env cargo test --locked -p reborn-app naming_capture -- --ignored --nocapture`.
  La capture isole le panneau en 1280 × 720 et le test simule la fin du
  tutoriel, vérifie le préremplissage, remplace le texte et valide au clic.
- Copie privée v38, champ vidé pour l’essai, écriture et relecture dans
  deux processus. Le profil du propriétaire est resté intact.
- Intégrer aussi `codex-barre-hud` (8c82586) pour le titre unique en fiche
  10. Les modifications de ce lot laissent le fichier HUD à son auteur.
  Essai combiné dans une copie temporaire sous Xvnc avec `REBORN_SAVE_ON=1`,
  validation au clic puis second chargement du client. Le panneau ne se
  rouvre plus. En forçant la barre au niveau 2, le nom apparaît une fois
  entre l’étoile et le bord droit de la plaque, comme sur la référence
  pour le titre par défaut. Les marges et la taille de la barre diffèrent.

## À reporter par l’intégrateur dans le tableau et les inconnues

La référence Waydroid du 30 décembre à 22 h 48 montre la barre seule.
Aucune capture du panneau original disponible. La croix apparaît à droite
de l’anneau sur la capture du client. Vérifier son ancrage et le titre
avant validation visuelle. Restent la création complète d’un profil neuf,
la longueur exacte du bourrage terminal et l’essai propriétaire du parcours.
