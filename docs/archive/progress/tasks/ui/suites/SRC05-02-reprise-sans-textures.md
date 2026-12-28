# SRC05-02 — Écran de reprise « aucune texture » (cache absent)

Fiche fille de [SRC05](../../../ui-src05.md), issue de l’enquête SRC05
(28 décembre 2026, base `eef9dadb6af65e957d2b1f542e014eee8331f4d7`).

Aucun titulaire : la mission d’[EXT01](../../ui-ext01.md) couvre « erreur de
cache » mais son périmètre d’écriture est limité à
`crates/reborn-app/src/scene_ui.rs`, alors que l’écran mesuré vit dans
`main.rs`. Le périmètre doit être tranché par le coordinateur avant écriture.

## Contexte autonome

Dépôt Rust *Ice Age Village Reborn*, base à fixer par le coordinateur.
Références : `research/65-ui-socle.md` §2 (ligne « Chargement », clés
`MainMiscLoading`/`MainMiscTapToCont`/`MessageLoadingScreenHint*`),
`research/64-ui-panneaux.md` (`P=1` chargement / astuce, `P=42`/`53`/`62`
téléchargement), `docs/progress/ui-src05.md` §5 #23 et §8 I13.

Comportement mesuré du client (base ci-dessus, lecture seule) :

- `main.rs` l. 2993–3030 : si `load_atlases(&cache)` rend une liste vide, le
  client reste dans une boucle dédiée avant tout écran de jeu ;
- cette boucle affiche deux textes **littéraux, hors `.LANG`** :
  un message technique contenant le chemin du cache, et une consigne de
  reprise en français ;
- issues : `Échap` quitte le processus, `Entrée` ou un clic sur la scène
  « Loading » relance la tentative ; aucun autre contrôle, aucune barre de
  progression, aucun retour vers les écrans voisins ;
- l’écran de chargement normal (`main.rs` l. 3619–3670) utilise bien les clés
  `.LANG` ; seul le cas « aucune texture » ne le fait pas ;
- `Screen::Loading` (`reborn-render`) est le seul état déclaré pour ce cas, et
  il ne porte aucun des deux messages.

## Résultat demandé

1. Remplacer les deux littéraux par des clés `.LANG` existantes ou par un
   repli `MessageQuestionMark`, jamais par une chaîne en dur.
2. Décrire l’état (cache absent, partiel, prêt) et le rendre actionnable :
   sortie ou reprise explicite, sans blocage ni écran vide.
3. Ajouter un test couvrant cache absent / cache partiel / cache prêt, sans
   cache réel (données synthétiques).
4. Ne pas modifier la géométrie de l’écran de chargement normal.

## Périmètre et chemins réservés (à confirmer par le coordinateur)

- `crates/reborn-app/src/main.rs` (boucle `load_atlases`) — intégrateur ou
  extension du périmètre d’EXT01, à décider par le coordinateur.
- `crates/reborn-app/src/scene_ui.rs` (état `intro`) — périmètre actuel
  d’EXT01.
- Aucun chemin de cache réel, aucune capture, aucun journal dans Git.

## Cas de recette obligatoires

| Cas | Chemin | État initial | Action | Attendu | Test |
|---|---|---|---|---|---|
| Cache absent | répertoire vide | démarrage | attendre | message localisé, jamais de chemin technique brut | test synthétique |
| Reprise | cache absent | écran de reprise | `Entrée` | nouvelle tentative, pas de sortie implicite | test synthétique |
| Sortie | cache absent | écran de reprise | `Échap` | sortie propre | inspection + test |
| Cache partiel | un atlas sur deux | démarrage | attendre | chargement normal, aucune boucle d’erreur | test synthétique |
| Cache prêt | cache complet | démarrage | attendre | chargement normal inchangé | test existant |
| Langue | locale longue | cache absent | afficher | texte non tronqué, non superposé | test de libellé |

## Vérification et remise

- `bash tools/agent.sh env cargo test --locked -p reborn-app`
- `./dev build`, `./dev smoke` (toute modification du client), puis rejouer
  le chemin sur un profil temporaire et un cache **vide**.
- `./dev agent check`, `python3 tools/infra/links.py`
- Note `docs/progress/<tache>.md` : base, chemins, symboles, signatures,
  tests, limites, prochaine vérification. Indexer par chemin, relire,
  `./dev guard`, puis `./dev agent finish`.
