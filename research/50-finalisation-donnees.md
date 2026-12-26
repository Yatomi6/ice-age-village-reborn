# E7 — vérification locale du 26 décembre 2026

Sources en lecture seule, APK local resigné, tables du cache et projet iav copié
dans ~/tmp/ghidra_proj_e7, analyzeHeadless -readOnly -noanalysis, Info.java
imageBase=00100000. Les numéros de fonction sont des adresses Ghidra.
Les conclusions sont limitées à cette livraison.

## Découpage avant implémentation

Les longueurs sont en octets, les entiers little-endian, S désigne une chaîne
UTF-8 de longueur u16. Vérification indépendante par parcours séquentiel des
fichiers du cache. Confiance élevée pour les limites observées.

| Table | Corps après compteur u32 | Contrôle indépendant |
|---|---|---|
| 020 | S, u32, S, S | Une ligne, deux chaînes finales de quatre lettres, fin exacte. La taille fixe de 16 octets après le nom est accidentelle. |
| 021 | u32, S, trois u32 | 330 lignes, premier mot égal au rang à partir de zéro sur toutes les lignes, 5 zéros finaux. Les trois colonnes ont 5, 2 et 2 valeurs distinctes. |
| 027 | S, S, S, deux u32 | 37 lignes, trois colonnes de chaînes distinctes par ligne, troisième colonne de codes pays apparents, 3 zéros finaux. Premier entier invariant, second unique. |
| 010 | Premier u32 brut, puis nombre de sections u32, puis sections de la note 49 | 8 sections jusqu’à EOF. Confiance moyenne pour le compteur (un seul spécimen). Le premier mot ne correspond au CRC32 standard ni du suffixe après 4 octets ni du suffixe après 8 octets. |

## Images

Sur 280 candidats BSprite, trois blobs de 66 octets finissent par un marqueur
et deux dimensions u16 après les animations. Il reste zéro octet pour les
pixels, même un bloc ETC1 demande huit octets. Deux blobs de 155 octets
contiennent à l’offset 59 un PNG de longueur u16 préfixée, puis deux octets
hors PNG. Les cinq chunks ont des CRC32 corrects. Pour reproduire, lire chaque
longueur big-endian, vérifier le CRC sur type et données, puis appliquer
zlib.decompress aux IDAT concaténés. IHDR donne 1 × 1, indexé 8 bits, sans
entrelacement. La seule ligne requiert deux octets (filtre et indice).
Un seul est produit, le filtre. La palette à une entrée permettrait de supposer
une couleur mais ne rétablit pas l’indice absent. Confiance élevée sur les
troncatures, aucune conclusion sur leur caractère intentionnel.

## Contrôles de sémantique

Rejouer les agrégats avec IAV_CACHE pointant explicitement sur le cache
privé de l’import, puis lancer les deux tests suivants.

```bash
bash tools/agent.sh env cargo test --locked -p reborn-formats verifies_local_cached_tables -- --nocapture
bash tools/agent.sh env cargo test --locked -p reborn-formats local_schema_evidence -- --ignored --nocapture
```

- 006658e4 lit les huit entiers consécutifs de +e8 à +104. 00670858
  étend avec signe +ec/+f0. La vente 006f1a90 crédite +f4 au portefeuille
  0. La note 33 corrige ainsi les anciens décalages de la note 24.
- 004e2fc8 transmet le même débit signé et le même sélecteur +6c à
  008085cc et à 00670858. Ce dernier les écrit à +90 et +9c. Ceci
  réfute la lecture comme minuterie sur ce chemin. 0082ecdc et 0082edbc
  conservent le flag +d8, sans montrer la distinction entre emplacement
  verrouillé et autre état. Confiance élevée pour les copies et le débit.
- 006681ac relit le mot +30 après la sentinelle étendue. Dans 004dcfd0 la
  branche spéciale lit le premier mot de l’objet, tandis que le prix et
  la devise sont à +5c et +6c. L’équivalence entre ce premier mot et +30
  supposée par placement_cost reste de confiance basse.
- 00830cb8 lit +c0 et +c4 puis la chaîne +a8 et +cc, sans lecture de +c8.
  004cbb10 consomme néanmoins trois montants pour les slots 1, 0 et 5.
  006cb96c crédite la seconde récompense de quête au même slot 1.
- 006c6428 a un cas 0x18 partagé et un cas 0x2d avec parcours et
  comparaison de noms. Leur présence dans le répartiteur ne prouve
  aucune instance dans les données. Le rapprochement du second avec
  un maximum de décoration (note 33) ne suffit pas à en déduire le but.
- Pour chaque fichier AMZ désigné par 013, lire le nombre de parcelles
  à la deuxième ligne puis le nombre d’objets après ces parcelles. Aucune
  des neuf valeurs d n’est ce nombre. Confiance élevée sur cette réfutation.
- 008be220 utilise 0067d604 pour +30, comme 0067cf20 pour la colonne
  flottante de 000. Sur 576 lignes, 572 représentations IEEE 754 ont une
  partie fractionnaire. Confiance moyenne pour f32, bits bruts conservés.

## Conteneur audio hors manifeste

Sur le fichier VXN local cité en note 41, les chunks ont un type de quatre
octets suivi d’une taille u32 little-endian hors en-tête. Le premier chunk
VoxN de 16 octets annonce la longueur totale à +16 depuis le début du
fichier et le début du contenu Data à +20. Segm contient un compteur u32
puis six mots u32 par segment. Les deux premiers mots donnent le déplacement
relatif et la longueur. Les deux intervalles contigus couvrent exactement
Data jusqu’à EOF. Confiance élevée sur les bornes, aucune hypothèse sur le
codec ou les autres mots. Le contrôle saute les données sonores.

## Vues complémentaires

- 007c6480 charge l’index 0x1c, puis étend les douze short en int
  dans le même ordre après résolution du nom par 007c0298. Aucun bit
  de signe actif sur la ligne locale. Confiance élevée sur le stockage,
  moyenne sur l’extension signée hors échantillon.
- 00526f88 compare +84 au niveau du joueur. Selon la note 28 §5.1,
  c’est le quatrième u16 fixe de 018. Confiance élevée.
- 00830cb8 lit les quatre chaînes de slots même si une chaîne intermédiaire
  est vide. Leur position est significative pour 00831ab0 (note 31).
  L’aller-retour doit donc conserver ces vides. Confiance élevée.
