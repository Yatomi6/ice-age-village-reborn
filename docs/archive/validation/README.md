# Validation des écrans — référentiel de conformité et checklist

Référentiel V4 (branche `agent/checklist-ecrans`, 26 décembre 2026) pour
valider écran par écran le client Reborn après R3. Synthèse et provenance :
[research/44-checklist-ecrans.md](../../../research/44-checklist-ecrans.md).
Aucun asset, texte `.LANG`, son, sauvegarde ou capture propriétaire n'est
versionné : ce dossier ne contient que des clés, des noms de son, des
coordonnées de mesure et des procédures.

## 1. Périmètre et statut des écrans

Statut au 26 décembre 2026 (base `63cb4d9`, R3 attribuée, non intégrée) :

- **client** : écran ou panneau accessible dans `crates/reborn-app` (avant R3) ;
- **capture V3** : capture client 1280×720 existante dans
  `research/36-campagne-captures.md` ;
- **référence** : capture originale disponible (HUD village seulement,
  938×522) ;
- **à produire** : écran attendu par l'original, absent ou incomplet côté
  client.

| Fichier de checklist | Écrans couverts | Client | Capture V3 | Référence |
|---|---|---|---|---|
| [01-titre-chargement.md](01-titre-chargement.md) | Titre, chargement, Continuer | oui | oui (`01-titre`) | non |
| [02-hud-village.md](02-hud-village.md) | HUD village, placement, bulles, popups | partiel | oui (`02-village`) | oui (HUD 938×522) |
| [03-boutique.md](03-boutique.md) | Boutique / Stuff, catégories, achat, vente | partiel (panneau latéral) | oui (`03-boutique`) | non |
| [04-quetes.md](04-quetes.md) | Objectifs, liste/détail de quête, tutoriels | partiel (bandeau) | non | non |
| [05-nurserie.md](05-nurserie.md) | Nurserie, éclosion, familles | non | non | non |
| [06-collections.md](06-collections.md) | Collections, récompense, partage | oui | oui (`04-collections`) | non |
| [07-succes.md](07-succes.md) | Succès, popup de succès | oui (panneau) | oui (`05-succes`) | non |
| [08-menu-aide.md](08-menu-aide.md) | Menu/pause, options, langue, aide, crédits, contact | partiel | non | non |
| [09-vip-iap-evenements.md](09-vip-iap-evenements.md) | VIP, IAP, bonus quotidien, événements | non | non | non |
| [10-statut-village.md](10-statut-village.md) | Statut et nom du village, social | non | non | non |
| [11-mini-jeux.md](11-mini-jeux.md) | Mini-jeux, Dino World, loterie | oui (superposé `M`) | non | non |

Chaque fichier suit la même structure : écrans attendus, éléments d'interface,
clés `.LANG`, tables, sons, transitions, actions de test, scénario H2,
critères de réussite, limites et provenance.

Passe V8 du 26 décembre 2026 (base `5710733`, R6/R7 non intégrées) : exécution
sur les écrans restants (07 succès, 08 menu/aide, 09 VIP/événements, 10 statut
village, 11 mini-jeux). Rapport priorisé : [rapport-v8.md](rapport-v8.md) ;
note : [research/48-validation-restants.md](../../../research/48-validation-restants.md).
Les sections « Exécution V8 » sont ajoutées aux checklists 07 à 11 ; captures
locales hors Git dans `~/iav-validation/restants/`.

Passe V9 du 26 décembre 2026 (base `e07c9e3`, R7/H4 intégrées, R6 non
intégrée) : rejeu V5/V8 sur le client avec textures originales, mesures H2
avant/après et vérification des P0. Rapport priorisé :
[rapport-v9.md](rapport-v9.md) ; note :
[research/50-validation-post-r7.md](../../../research/50-validation-post-r7.md).
Glyphes magenta : résolus ; prix boutique `0` : résolus pour le cas V5 ;
entrée `M` des mini-jeux : toujours bloquée. Captures locales hors Git dans
`~/iav-validation/post-r7/`.

Passe V10 du 26 décembre 2026 (base `842577f`, R6/R7/R8 intégrées) :
revalidation ciblée après R8, avant/après des P0/P1. Rapport priorisé :
[rapport-v10.md](rapport-v10.md) ; note :
[research/51-validation-post-r8.md](../../../research/51-validation-post-r8.md).
Menu mini-jeux `M` : ouvert/fermé correctement (parties non lançables sur
profil niveau 1) ; prix boutique `0` : résolu ; recouvrements HUD et
libellés `[P]`/`[O]`/`[K]`/`ani_aardvark2` : retirés ; glyphes : 0 magenta ;
écrans R6 vérifiés ; menu/pause/aide, VIP/IAP/événements et statut
village toujours absents. Captures locales hors Git dans
`~/iav-validation/post-r8/final/`.

Passe V11 du 26 décembre 2026 (base `787357f`, V10 et R9 intégrées) :
validation des scènes R9 au clic réel (souris virtuelle uinput) et au
clavier sur 1280×720 et 938×522. Rapport priorisé :
[rapport-v11.md](rapport-v11.md) ; note :
[research/52-validation-post-r9.md](../../../research/52-validation-post-r9.md).
45 captures finales locales hors Git (`~/iav-validation/post-r9/final/`),
0 pixel magenta. Aide/`Menu` (`H`), Statut (`B`), VIP (`V`), Événements (`E`),
liens et boutons d'action, focus `F6`/`Maj+F6`, flèches et sélection de
lignes par clic validés. Écarts restants : écrans R9 de remplacement (pas
1:1), clic sur sol vide qui tente un achat, identifiants bruts
(`VIP_LEVEL_1`, `XMAS`, `ani_aardvark sprite…`), sons d'achat absents du
manifeste, pas de confirmation d'achat distincte, boutons hors transition
`Fade`, `Retour` toujours au village.

## 2. Méthode de capture et de comparaison (harnais H2)

Protocole détaillé : [research/35-validation-1to1.md](../../../research/35-validation-1to1.md)
et retour d'expérience de la campagne V3 :
[research/36-campagne-captures.md](../../../research/36-campagne-captures.md).

### 2.1 Préparation d'une paire

1. Fixer version APK, résolution, langue (`.LANG` `22.pak_000.bin` EN ou
   `22.pak_001.bin` FR), état de sauvegarde (profil isolé vide ou copie
   privée) et instant de capture.
2. Capturer l'original et le client à la **même résolution**, sans
   redimensionnement ni bordure de compositeur. Résolution de référence à
   choisir et figer : 938×522 (captures Android existantes) ou 1280×720
   (fenêtre native actuelle du client) — ne jamais mélanger les deux pour un
   même scénario.
3. Stabiliser les animations (attendre au moins 0,5 s après l'action) ou
   recadrer une zone fixe avec `crop`.
4. Archiver hors dépôt, dans `~/iav-validation/`, le manifeste, les captures,
   les diffs, le rapport, le journal et le SHA Git.

### 2.2 Manifeste et commande

Manifeste JSON `~/iav-validation/suite.json` (chemins relatifs au dossier du
manifeste) :

```json
{
  "defaults": {"threshold": 0, "max_diff_ratio": 0.0, "crop": null},
  "scenarios": [
    {
      "name": "village_hud",
      "original": "orig/village-hud-1280x720.png",
      "reborn": "client/village-hud-1280x720.png",
      "crop": [0, 0, 1280, 240]
    }
  ]
}
```

```bash
bash tools/agent.sh env python3 tools/playthrough_scenarios.py \
  ~/iav-validation/suite.json \
  --report ~/iav-validation/rapport.json \
  --diff-dir ~/iav-validation/diffs
```

Codes de sortie : 0 `pass`, 1 `fail`, 2 `error`. Seuils de départ :
`threshold = 0`, `max_diff_ratio = 0`. Relâcher seulement avec une
justification archivée (anticrénelage, police système, compression PNG).
Un écart de dimensions est un `fail` (`size mismatch`).

### 2.3 Non-régression

Rejouer le même manifeste après chaque changement de rendu/interface. Tout
scénario `pass` devenant `fail` ou `error` est une régression. La
non-régression compare le client à lui-même ; la conformité 1:1 compare le
client à l'original.

## 3. Conventions de nommage local (hors dépôt)

- Dossiers : `~/iav-validation/orig/`, `~/iav-validation/client/`,
  `~/iav-validation/diffs/`, `~/iav-validation/logs/`.
- Fichier : `<NN>-<ecran>-<etat>.png`, ex. `03-boutique-onglet-animaux.png`.
- Chaque scénario porte le nom de l'écran et de l'état ; un état = une
  capture. Les captures V3 existantes (`client/01-titre.png` à
  `client/05-succes.png`) gardent leur nom.
- Un journal client local (`client.log`) accompagne la campagne ; il reste
  hors Git.

## 4. Correspondance actions client (avant R3)

Touches vérifiées dans `crates/reborn-app/src/main.rs` : `Return`/`Espace`
(quitter le titre), `P` (boutique suivante), `X` (vendre), `C` (collecter),
`O` (collections), `K` (succès), `M` (mini-jeux), `S` (sauvegarder), flèches
(curseur de placement), `Tab` (mode), `F3`–`F5` (diagnostic/mods). Les
touches propres à R3 ou ajoutées plus tard doivent être reportées dans la
colonne « Action » de chaque checklist.

## 5. Règles de conformité

- Aucun libellé de diagnostic (`[P]`, `[O]`, noms techniques) dans une
  capture de conformité ; ils relèvent de la revue, pas du 1:1.
- Chaque élément coché cite sa preuve : capture locale, clé `.LANG`, son
  `sfx_*`, adresse Ghidra ou ligne de table.
- Une valeur non démontrée reste marquée « à confirmer » avec son niveau de
  confiance ; ne pas cocher un critère sans capture ou journal à l'appui.
