# Tranche 1 · Relais du 30 décembre 2026

## 30 décembre — boutique, profil neuf

[Soldes](../../research/98-soldes.md), [marqueur](../../research/98-marqueur.md)
et [retournement](../../research/98-b6.md) contrôlés sur le paresseux en français
et en anglais à 955 × 522. Le recto retrouve la même empreinte après
retour. En anglais, un appui sur le prix pendant la rotation ne lance
pas la pose. Après retour, le prix lance la pose dans les deux langues.
Essai propriétaire et comparaison à l’original en attente. Autres
cartes et retour en boutique après dépense non vérifiés.

**Essai propriétaire non concluant**, à l'exception de **M1 et M2**
(cadenas *Amis*, nurserie vide), validés le 30 décembre 2026. Garder la
tranche ouverte. Le
[retour détaillé](ecarts-tutoriel.md) sert de liste de vérification.
Le [prompt de relais](../prompts/relais-tutoriel.md) est prêt à copier.

## Ce qui tourne

Sur la machine de développement, le dernier contrôle privé en français
à 955 × 522 passe du logo au dialogue initial, au zoom, au menu, à la
boutique P19, à la pose puis au panneau P6 et au second occupant.

```bash
git status -sb
./dev doctor
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Le chemin sous /var/tmp est local et peut disparaître. Vérifier sa présence
et le contenu du cache avant le test. Sur une autre machine, consulter
[le guide d’import](../import.md) et utiliser le chemin du cache privé
compatible. Aucun fichier de jeu n’est fourni dans Git.

Ce mode de diagnostic utilise un profil local sans sauvegarde. Le journal
`Exhausted` signifie que les deux étapes Habitat et Animal sont épuisées.
Le passage au niveau 2 et la fin du tutoriel restent à démontrer. Le trajet
automatique de démarrage reste suivi dans U028.

## Où reprendre

M1 et M2 sont validés. Reprendre [le relevé](ecarts-tutoriel.md) pour les
autres écarts du même parcours. En cas de blocage, consigner
la branche manquante et avancer sur un autre point indépendant.

Dans `crates/reborn-app/src/loading/`, suivre `hud.rs` pour le menu,
`village.rs` pour le monde, `market.rs`, `market_info.rs` et `coin_price.rs` pour P19,
`companion.rs` pour P6. La file locale est dans
`crates/reborn-core/src/tutorial.rs`. Pour la suite, relier la progression
du profil à [la branche niveau 2](../../research/92-marcheurs.md) puis
au [second dialogue](../../research/84-suite-dialogue.md).

## Sources à ouvrir selon le problème

- [Tableau](board.md), [registre](../../UNKNOWNS.md), [fiche technique](tranche-1-demarrage.md).
- [Loupe](tranche-1-loupe.md) pour les branches, [Appels et Champs](tranche-1-sonde.md)
  pour les arguments et écritures. Vérifier la couverture des exports locaux.
- [Historique](historique-tranche-1.md) et [journal](../../research/77-journal-decouvertes.md)
  à consulter au besoin. Les constats récents du propriétaire priment sur les
  anciennes mentions de contrôle visuel pour déterminer ce qui reste ouvert.

## 31 décembre — état de reprise

- `main` : tout le parcours du tutoriel se déroule du logo à l'achat du bébé
  (voir `PROGRESS.md`, section du 31 décembre).
- **Lancement** : `REBORN_P55_LANG=<n> ./dev run <cache>` (+ `REBORN_SAVE_ON=1`
  pour la sauvegarde). Aucune autre variable.
- **Captures** : `docs/progress/captures-ecran.md` — écran virtuel
  (`tools/infra/ecran-virtuel.sh`, Xvnc, invisible) ou rendu hors écran
  (`REBORN_TEST_CAPTURE`).
- **Problèmes confiés à Codex** : `docs/progress/problemes-codex.md` (dialogue
  de Sid, barre du HUD, fond de boutique B4, croix B7, renommage du village).
- **Restent ouverts** : H3 (déplacement de l'habitat), police des catégories de
  la boutique (point 21), Manny/Sid du mauvais côté (point 20).
