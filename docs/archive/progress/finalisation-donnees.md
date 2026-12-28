# E7 — Finalisation des données, 26 décembre 2026

Branche `agent/finalisation-donnees`, base
`c739923966fafb0eb81c410ae0032e91dd5af379`. Reprise I3, E4–E6, Q3 et N3.
Le bilan couvre les fichiers livrés dans l’APK local resigné. Les résultats
ne s’étendent pas aux DLC, aux paramètres distants ou aux autres versions.

**Bilan** — 31 tables reconstruites à l’octet près, 16 langues comparées,
275 textures produites sur 280 candidats. Les cinq rejets ont une cause
vérifiée. La signification de plusieurs colonnes reste indéterminée.
La conformité sémantique complète n’est donc pas démontrée.

## Lecture des preuves

- **R** désigne le test `verifies_local_cached_tables_read_only_when_available`
  avec `IAV_CACHE` explicite sur le nouvel import. Il exige les 31 fichiers.
  **E** désigne `local_schema_evidence`, exécuté séparément sur ce même cache.
  Les effectifs et cardinalités sont des agrégats, jamais des valeurs injectées.
- Les adresses sont celles de la copie privée Ghidra, base 0x100000.
  [Note 50](../../../research/50-finalisation-donnees.md) pour les méthodes,
  les contre-exemples et les commandes. Les notes numérotées sont sous
  `research/`. Les conclusions E7 remplacent les constats antérieurs
  incompatibles, notamment les comptes des notes 39 et 43.
- **Absent** concerne la source nommée. **Indécodable sur échantillon**
  signifie que plusieurs interprétations expliquent les mêmes octets.
  L’absence de preuve d’un usage ne prouve pas son absence du binaire.
  **Non établi** signale une limite de l’enquête, sans revendiquer la clôture
  de la sémantique. Les confiances portent sur les affirmations indiquées.

## A — Extraction et import

| Élément | Statut | Preuve | Confiance |
|---|---|---|---|
| APK et reprise | Testé | Import neuf puis reprise dans le même dossier privé, 74 groupes, 743 fichiers à convertir, 146 entrées AMZ. Index conforme au disque selon audit_donnees. | Haute |
| Textures | Testé | 275 PNG, 275 métadonnées, 5 rejets sur 280. Alpha opaque des plans couleur seuls inféré des longueurs, I3. | Haute pour les comptes, moyenne pour l’alpha |
| 30_002 | Pixels absents | 66 octets. Les 5 derniers portent le marqueur et les dimensions. Aucune donnée après. | Haute |
| 40.pak_002 | Pixels absents | Même fin à 66 octets, aucun bloc de 8 octets disponible. | Haute |
| 60_011 | Pixels absents | Même fin à 66 octets, aucune donnée après les dimensions. | Haute |
| 15_001 | PNG indécodable en l’état | Flux indexé inclus, CRC valides, une ligne de deux octets attendue, un seul octet décompressé. Le lecteur PNG rejette la ligne. | Haute |
| 30_010 | PNG indécodable en l’état | Même vérification indépendante à l’offset 59. Indice du pixel absent. Aucun des deux blobs ne prouve un plan ETC1 tronqué. | Haute |
| Tables | Décodé et testé | 31/31, de 000 à 030, R. Comparaison récursive avec le cache partagé sans différence. | Haute sur les octets |
| Langues | Testé | 16/16 fichiers identiques au cache partagé par diff -qr. Le lecteur LANG reste permissif. La comparaison ne valide pas chaque traduction. | Haute sur les octets |

## B — Formats et limites du round-trip

| Élément | Statut | Preuve | Confiance |
|---|---|---|---|
| 21_006 | Décodé et testé, rôle indécodable sur échantillon | R et test de troncature. Une seule ligne de cinq mots. Aucune variation pour départager indices, quantités et indicateurs. Note 40. | Moyenne sur la partition, basse sur le rôle |
| 21_007 | Enregistrements absents | R et parses_empty_21_007_and_21_008_stubs. Compteur nul, quatre zéros réservés, EOF. | Haute |
| 21_008 | Enregistrements absents | Même contrôle strict de huit octets, aucun enregistrement permettant d’inférer un schéma non vide. | Haute |
| 21_010 | Compteur décodé et testé, premier mot non établi | R, 8 sections jusqu’à EOF. Rejet d’un compte incohérent dans les deux sens. Les deux CRC32 testés ne correspondent pas au premier mot. Un seul préfixe ne distingue pas marqueur et identifiant. | Moyenne pour le compteur, basse pour le premier mot |
| 21_020 | Décodé et testé, désignation non établie | R, parse_020_fields. Une chaîne, un entier, deux chaînes avec longueurs. Une seule ligne ne permet pas de choisir le rôle des codes. | Haute sur les frontières |
| 21_021 | Décodé et testé | R et E. 330 indices consécutifs, chaîne et trois mots, cinq zéros finaux. Les deux derniers mots ne varient chacun que sur une ligne. Pas de preuve du style ou du rôle de ces mots. | Haute sur les lignes, basse sur le rôle |
| 21_026 | Décodé et testé, rôles partiels | 0081ab20 et 008be220, R et E. 576 premiers mots distincts, quatre seconds. Deux textes, deux mots, +30 interprétable en f32 (572 fractions), trois mots. Aucune unité fournie par le lecteur de copie 0067d604. | Haute sur le schéma, moyenne sur f32, basse sur les unités |
| 21_027 | Décodé et testé | R et E. 37 triplets de chaînes suivis de deux mots. 37 codes distincts de deux majuscules, premier entier constant, second unique. Le lien avec une ressource précise reste non établi. | Haute sur le schéma, moyenne pour les pays |
| 21_028 | Décodé et testé, rôle indécodable sur échantillon | 007c6480 lit douze short élargis en int, clé LT par 007c0298. R et test de signe synthétique. Une seule ligne sans bit de signe haut, aucune variation interligne. | Haute sur l’ordre, moyenne sur le signe |
| 21_003 et 012 | Décodé et testé | Conservation des positions intermédiaires vides, y compris les quatre slots de collection. Les vues de jeu filtrent toujours les cases vides. | Haute |
| 21_000, 009, 011, 014 à 017, 019 | Testé | R, parseurs et encodeurs de table_roundtrip. Le format 015 commence par une configuration, sans compteur global. | Haute sur ce corpus |
| Cas limites | Testé | structured_rows_require_exact_lengths_and_bounded_padding teste les coupures à chaque octet des trois nouvelles lignes, UTF-8 invalide, suffixes nuls de 8 et 9 octets, suffixe non nul et compte maximal sur les 31 API. Tests dédiés des bits flottants, stubs et cases vides. | Haute sur ces cas |

## C — Données de jeu

| Élément | Statut | Preuve | Confiance |
|---|---|---|---|
| 21_001 ints[1] et [2] | Copie décodée et testée, unité non établie | 006658e4 puis 00670858, +ec/+f0 étendus avec signe vers +18/+30. E trouve 217 non nuls chacun, 22 et 2 valeurs distinctes. La copie n’effectue aucune conversion de temps. | Haute pour la copie, basse pour la gestation |
| ints[3] | Décodé et testé | +f4 crédité au slot 0 par 006f1a90 à la vente. R, E et note 33. | Haute |
| ints[6] | Non établi | +100, 2 valeurs distinctes, 750 non nuls. E et 006658e4. La distribution binaire ne distingue pas compteur borné et drapeau. | Haute sur le stockage, basse sur le rôle |
| ints[7] | Décodé et testé | +104, bonus de décoration en pourcentage, note 33, 008696e4, test decoration_aura_overlap_and_vip_bonus. | Haute |
| v114 et v118 | Non établi | 006658e4 et E, 17 et 115 valeurs distinctes. Le chargeur lit deux mots sans devise ni unité. La plage seule ne prouve ni niveau ni prix. | Haute sur les mots, basse sur le rôle |
| 21_002 tag | Marqueur décodé et testé, usage ordinaire non établi | 006681ac relit +30 après la sentinelle. R et parses_short_and_extended_market_prices. 180 tags distincts. La ligne de tag 2 et celle de flags 2 sont distinctes. 004dcfd0 teste +0, aucune équivalence démontrée avec +30. | Haute pour la branche étendue, basse pour l’assimilation |
| 21_002 flags | Décodé et testé sur le chemin boutique | 004e2fc8 utilise +6c comme slot de solde et débit. Quatre valeurs dans E. 004dcfd0 force le slot 5 sur une branche spéciale. Test currency_slots_and_placement_cost. | Haute pour le slot direct |
| 21_005 icônes et badge | Champs décodés et testés, affectation non établie | 0083203c, R et E. +64/+68/+6c ont chacun 37 valeurs distinctes. L’unicité ne distingue pas trois clés de ressource de trois autres identifiants. | Haute sur les offsets, basse pour les noms |
| 21_005 extra_a/b et kind 0 | Champs décodés et testés, déclencheur non établi | +78/+7a, deux u16, respectivement une et 37 valeurs distinctes. L’unique succès spécial ne permet pas de généraliser son déclencheur. Note 31. | Haute sur la structure, basse sur l’usage |
| 21_012 +c8 | Absent du fichier | 00830cb8 saute ce champ, R exact sans lui. 00831a70 lit +200 décimal en mémoire et 004cbb10 utilise le slot 5. | Haute |
| 21_013 b/c/d | Hypothèse réfutée, rôles non établis | E et lecture des neuf cartes AMZ. Neuf valeurs distinctes par colonne. Aucun d égal au nombre d’objets. Les cartes ne nomment pas les colonnes. | Haute pour la réfutation |
| 21_018 | Niveau décodé et testé, autres rôles non établis | 00526f88 compare +84 au niveau. R et unlock_level. Sur dix lignes, 6/9/9 valeurs distinctes pour a/b/c et trois listes différentes. Ni les unités ni la nature de prérequis ne découlent du comptage. | Haute pour le niveau, basse pour le reste |
| 21_022 | Structure décodée et testée, fin non établie | R et E. Les sept colonnes finales ont 6, 5, 1, 1, 1, 1, 1 valeurs distinctes. Cinq constantes et deux suites ne permettent pas d’inférer une durée ou une unité. | Haute sur la structure |
| 21_023 | Décodé et testé | R, 007fcb1c, 007fdd20 et 007fe054, avantages signés indexés par clé et niveau, test parses_vip_benefit_with_negative_value. Flag invariant, effet alternatif indécodable sur échantillon. | Haute pour les valeurs |
| 21_024 | Décodé et testé, ressource exacte non établie | R et parses_vip_benefit_info. Quinze fiches de métadonnées, clés et catégorie. Aucun lien unique démontré entre le couple numérique et une image. Note 19. | Haute sur les champs |
| 21_025 | Décodé et testé | R, parse_labels, triplets clé/groupe/valeur. Usage VIP documenté en notes 19 et 24. | Haute sur les chaînes |
| 21_026 à 028 | Voir B | Contrôles R et E et lecteurs natifs détaillés ci-dessus. | Selon B |
| 21_029 | Décodé et testé, unité non établie | R, 007fa11c et 0082e520, parses_level_progress. Deux identifiants identiques et invariants, niveaux égaux au rang, aucune unité du montant dans le lecteur. | Haute sur la structure |
| 21_030 | Décodé et testé, cibles des tableaux non établies | R, E, 0082e2e8 et parses_tier. Cinq intervalles, cinq tableaux A distincts, cinq B distincts et un seul C. Ni le schéma ni ces cardinalités ne donnent une clé étrangère unique. | Haute sur les bornes, basse sur les cibles |
| Récompense b | Décodé et testé | E trouve deux quêtes non nulles. 006cb96c crédite le slot 1, même slot que les glands de 004cbb10. Notes 23 et 31. | Haute pour le slot, moyenne pour le nom |
| Tâche 24 | Absente de la table | E sur 1 518 tâches, aucune occurrence. Cas 0x18 partagé dans 006c6428. | Haute |
| Tâche 45 | Absente de la table | Même parcours, aucune occurrence. Cas 0x2d distinct dans 006c6428. Le code disponible ne fournit pas d’objectif livré. | Haute |
| Nurserie timer_or_value et kind | Décodé et testé sur achat | 004e2fc8 et 00670858, débit signé et slot, note 50. Tests named_slot_roundtrip_with_extreme_values et empty_capture_shape_roundtrips. | Haute sur ce chemin |
| Nurserie flag | Indécodable sur les états observés | 0082ecdc et 0082edbc stockent un octet à +d8. Les deux captures identiques de la note 22 ne montrent aucune transition. 00670858 teste +c0 pour la disponibilité. | Haute sur le stockage, basse sur le sens |
| Kana | Décodé et testé | Export glyph_mapping, 166/166 positions 107 à 272 de l’atlas 7 dans la plage Unicode kana. Tests Python et contrôles visuels de la note 25. | Haute sur le bloc |
| Glyphes extras | Absents ou indécodables en caractère unique | Export 9 813/9 861. Sur 48 cases, 14 métriques, quatre vides latines, 28 assemblages latins sans correspondance univoque et deux carrés japonais identiques à un troisième dessin. Note 25 et tests glyph_mapping. | Haute sur les comptes, moyenne sur la classification |
| sfx_roulette_tick | Banque absente, WAV présent | audio_coverage, espace final dans le XML, libellé normalisé trouvé parmi les WAV du manifeste, champ banque vide. | Haute |
| m_lose | Label absent du manifeste, fichier partagé | Deux labels XML pour un seul nom MPC. Le WAV correspondant est indexé sous sfx_lose. Aucune duplication de fichier requise. | Haute |
| m_minigame_water.vxn | WAV absent, conteneur décodé et testé | audio_coverage et doctest. Deux segments contigus couvrent Data exactement. Aucun décodage du flux sonore ni test de lecture. | Haute pour l’enveloppe |

## Transmission

Fichiers modifiés dans `crates/reborn-formats/src/` (animal_levels, breeding,
collections, npcs, quests, table_roundtrip, tables_extra), `crates/reborn-import/src/main.rs`,
`tools/audit_donnees.py`, `tools/audio_coverage.py`, note 50, guide d’import et
présente matrice. Les anciennes vues brutes restent disponibles pour compatibilité.
Le réencodage utilise les vues structurées. Aucune modification du cache partagé,
des sauvegardes, de la branche principale ou du projet Ghidra source.

Vérifications exécutées sur la branche avant remise

- Tests ciblés verrouillés de reborn-formats et reborn-import, R et E, import
  APK puis reprise, audit du cache privé, export glyph_mapping vers un dossier
  privé, audio_coverage --strict sur le cache partagé et doctest du lecteur VXN.
- `bash tools/agent.sh env cargo test --workspace` réussi, 216 tests réussis,
  deux ignorés par défaut. E a été exécuté séparément. Le test de sauvegardes
  originales dépendant de REBORN_CAPTURE_DIR reste ignoré.
- `python3 -m unittest discover -s tools -p 'test_infra*.py'` réussi, 52 tests.
- `./dev agent check` réussi avec avertissements Cargo et Clippy.
  `./dev agent conflicts --mine` ne signale aucun chevauchement.

La prochaine vérification utile est une observation des consommateurs natifs
des champs non établis, en priorité la relation entre le mot initial de
l’objet boutique et +30, puis les transitions du flag de nurserie. Aucun
test en jeu n’a été réalisé. Ne pas promouvoir les hypothèses de cette
matrice au rang de règles de simulation.
