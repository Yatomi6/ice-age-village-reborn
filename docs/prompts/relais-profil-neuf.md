# Consigne · lot `profil-neuf` — lancer comme une première fois, sans option cachée

Travaille en français. Lis `AGENTS.md`, puis le relevé du mode diagnostic :
`crates/reborn-app/src/loading.rs` (~l. 220-290), `village.rs`
`Projection::load(cache, market)` (~l. 947-1070) et `hud.rs` (~l. 460).

## La demande du propriétaire

> « Je ne veux pas de sauvegarde pour l'instant. Fais en sorte que le jeu se
> lance **comme si c'était la première fois à chaque fois**, et ne garde que
> l'option de **langue** et une option **sauvegarde on/off**. »

Aujourd'hui, le parcours du tutoriel n'est atteignable qu'avec la variable de
diagnostic `REBORN_HUD_PREVIEW=market`, qui fabrique un **habitat candidat**
(l'offre `ani_sloth` de `21_002`, la **première famille**, un emplacement
proposé) et charge 5 messages au lieu de 2. Sans elle, `family = None` et
`candidate = None` : le tutoriel se bloque après la boutique.

## Ce qu'il faut faire

1. **Supprimer la dépendance au mode diagnostic** : le jeu doit construire la
   **première famille** et l'**habitat candidat** à partir des données du
   profil neuf (les mêmes tables que `market`), **au démarrage**, sans variable
   d'environnement — c'est-à-dire que le lancement normal déroule le tutoriel
   complet (boutique → pose → paresseux → niveau 2 → …).
2. **Ne garder que deux options** au lancement :
   - **langue** : `REBORN_P55_LANG` (indice `.LANG`, déjà en place) ;
   - **sauvegarde on/off** : nouvelle variable (par exemple `REBORN_SAVE_ON=1|0`,
     défaut **0**) — quand elle vaut 0, **rien n'est lu ni écrit** : chaque
     lancement est un premier lancement ; quand elle vaut 1, la sauvegarde
     (format `IceAge*`) est utilisée.
3. **Retirer / neutraliser les autres modes** (`REBORN_HUD_PREVIEW=1`,
   `story2`, `market`) : soit supprimés, soit conservés uniquement derrière les
   tests (pas comme chemin de lancement normal). Dis dans ton relais ce que tu
   as gardé et pourquoi.
4. **Journal** : au démarrage, écrire clairement l'état (profil neuf, langue,
   sauvegarde on/off).
5. **Tests déterministes** : le lancement sans variable construit la première
   famille et le candidat (mêmes valeurs que le mode `market` d'avant) ; avec
   `REBORN_SAVE_ON=0` aucune écriture n'a lieu ; avec 1 la sauvegarde est lue.

⚠️ Ne casse pas : les écrans de démarrage (Gameloft → studios → chargement →
P55), le tutoriel (P24/P8, guidage, P6, P30, achat, éclosion), le HUD, la
réplique de Sid, la marche, la caméra.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/241-profil-neuf.md` et **commite après chaque
  étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Capturer ton écran (invisible sur l'écran du propriétaire)

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

Voir `docs/progress/captures-ecran.md`.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading.rs`, `loading/village.rs`, `loading/hud.rs`,
`main.rs`, `research/241-profil-neuf.md`,
`docs/progress/relais-profil-neuf.md`.

**Interdits** : le reste (`loading/quest.rs`, `intro.rs`, `walkers.rs`,
`level_up.rs`, `market.rs`, `companion.rs`, `birds.rs`, `ecran_demarrage.rs`,
`crates/reborn-core/**`, `crates/reborn-render/**`, `crates/reborn-formats/**`,
`crates/reborn-import/**`, `tools/**`, `Cargo.toml`/`Cargo.lock`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md`, `docs/progress/board.md`, `docs/prompts/**`).

## Livrables

`cargo test --locked -p reborn-app` pendant le travail ; **`./dev check`** une
seule fois à la fin ; **ne pousse pas, ne fusionne pas**. Termine par : SHA
complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
