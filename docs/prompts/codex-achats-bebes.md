# Prompt Codex — achat des bébés, éclosion, et boutique des animaux

Travaille en français. Lis `AGENTS.md`, puis les problèmes **F** (reste) et **I**
de `docs/progress/problemes-2027-01-01.md`. Notes utiles :
`research/226-interface-animaux.md`, `research/262-achats-animaux.md`,
`research/264-interface-tous-animaux.md` (lot retiré, pistes),
`research/220-nurserie-clic.md`, `research/229-nurserie-fin.md`,
`research/190-tuto-achat-bebe.md` et `docs/prompts/relais-tuto-achat-bebe-4.md`.

Dump des fonctions décompilées (hors dépôt) : `~/tmp/reborn-exports/all.txt`
(`python3 tools/cases.py --addr 0x… --show --lines 40`,
`python3 tools/resumes.py --query bébé`, `python3 tools/cases.py --dossier 0x86`).
Binaire : `~/apks/iav_work/lib/arm64-v8a/libiceage.so`
(adresse Ghidra = ELF + `0x100000`).

## ⚠️ Avertissement

Un lot précédent (`ee34b17`, « interface P6 par espèce ») a été **retiré** : il
cassait l'achat du bébé et de l'ami depuis la fiche P6. Ne recommence pas par
là : ici on part des fonctions de l'original (`00670858`, `00643ad8`,
`00671f6c`, `0066fee8`, `00680cdc`, `00681c94`, `00681074`…) et de
`research/264`, pas d'un changement de signature de `companion::Panel`.

## 1. Achat du bébé depuis l'interface de l'habitat (problème F, reste)

Aujourd'hui, dans `crates/reborn-app/src/loading/hud.rs` :
`habitat_buy_click(...)` → `adopt_baby(elapsed)` → `adopt_at_price` →
`quests.adopt(&mut nursery, baby, elapsed)` → puis
`self.page = Some(DrawerPage::Nursery)`. Le tutoriel passe (le journal affiche
`Tutoriel 6 : adoption validée (00670858) : ani_sloth emplacement 0, prix 1000,
solde …`), mais **hors tutoriel** :

- **le deuxième bébé** (et tout bébé hors tutoriel) ne s'achète pas depuis la
  fiche 3 de P6 — ou ne s'affiche pas dans la nurserie ;
- le **libellé** de la fiche affiche « Paresseux » au lieu de « **Bébé …** » ;
- l'**image** est celle de l'**adulte** au lieu du **bébé** ;
- le **nombre d'empreintes** (fiches 9/10 de P6, `paw_frame`) reste bloqué à 1
  au lieu de suivre le nombre d'animaux de l'habitat.

À faire : décoder la chaîne complète hors tutoriel
(`004e1838` → `004e2368` → `004e2fc8` → `00670858` → ouverture P30 `004cc148`
→ `00643ad8` nid libre → `00671f6c`), retrouver ce qui ne dépend pas du
tutoriel, et la rendre fonctionnelle **pour tous les animaux** :
prix (fiche 13 de P6), débit du solde, nid choisi, bébé posé dans le nid,
P30 ouvert sur l'œuf en ponte. La fiche et la vignette suivent **l'espèce et
l'âge** (bébé, `21_001` / `21_002` / clés `.LANG` `ElementName_Ani_*`).

## 2. L'éclosion : cœurs et pièces (problème I)

Pendant **l'éclosion** (P54, `00681c94` / `00681cf0` / `00681074`, voir
`companion.rs` :

- en **frottant les œufs**, il n'y a **pas de cœurs** — l'émission existe
  (`state.drops`, `HatchState`) : il faut retrouver la planche, la frame et
  l'animation d'origine et les peindre ;
- les **pièces** ne sont **pas en face de leur nombre** : décalage d'affichage
  (capture de référence hors dépôt : `/tmp/ref-eclosion.png`), à corriger
  depuis la table `19_054` / le code décompilé.

Vérifier aussi **l'animation de naissance** (la frame du bébé, la mise à
l'échelle, le passage de l'œuf au bébé, la fin de l'éclosion
`research/229-nurserie-fin.md`).

## 3. Boutique des animaux (P19) et leur achat (problème F.4)

Dans la **boutique**, la carte d'un animal doit montrer **l'image de l'espèce**
(adulte ou bébé selon l'offre), pas celle du paresseux ; le **nom**, le
**prix**, le **bouton** et **l'achat** ( famille / spécial / ami, lot
`achats-animaux` `0a4c706` qui marche aujourd'hui) restent fonctionnels. Le lot
retiré `ee34b17` a montré que `market_catalog` / `Market::load` sont fragiles :
ne casse pas les sections ni les verrous (`boutique-verrous` `5d42b0a`).

## Ce qu'il faut livrer

1. Une **note** (`research/` numéro libre) : la chaîne d'achat hors tutoriel,
   l'éclosion (cœurs + pièces), la carte boutique — **adresses à l'appui**.
2. L'**implémentation** des trois points.
3. Des **tests déterministes** : achat d'un bébé hors tutoriel (solde, nid,
   solde débité, bébé dans le nid) ; `paw_frame` suivant le nombre d'animaux ;
   libellé et vignette « Bébé » ; cœurs et pièces de l'éclosion ; carte de
   boutique pour au moins deux espèces.
4. Une **capture** de chaque écran (écran virtuel ou `REBORN_TEST_CAPTURE`).

## Capturer ton écran

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

Voir `docs/progress/captures-ecran.md`.

## Règles

- **Aucune valeur inventée** : provenance pour chaque constante (adresse, table,
  clé `.LANG`, asset) ; sinon `UNKNOWNS.md`.
- Ne casse rien de validé : tutoriel complet, HUD, P19 et son fond, croix,
  menu, déplacement des bâtiments, inventaire, renommage, déblocage, **achat
  bébé/ami** (fiche 3 et 13 de P6), sélection des objets.
- Lancement : `REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
  (+ `REBORN_SAVE_ON=1`). Aucune autre variable.
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours de
  route, `./dev check` une fois à la fin, commits par responsabilité,
  **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD`, les `UNKNOWNS` ajoutées, la commande de
  lancement recopiée.
