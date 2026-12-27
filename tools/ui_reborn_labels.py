#!/usr/bin/env python3
"""Inventaire par écran des clés `.LANG` utilisées par l'UI Reborn (tâche R13).

Lit les blobs de localisation du cache local (`~/iav-cache/lang/22.pak_*.bin`,
chemin surchargeable) et produit, pour chaque écran de l'UI Reborn :

- les clés attendues avec leur texte anglais (`22.pak_000.bin`) et français
  (`22.pak_001.bin`) ;
- les clés **absentes** d'un blob ou des deux (statut `missing*`) ;
- les clés présentes mais avec un **texte vide** (statut `empty*`) ;
- les familles de clés (préfixes) avec leur nombre de clés et de textes vides.

Sorties : Markdown (`--md`) et/ou JSON (`--json`), plus un résumé sur stdout.
Aucun cache réel n'est requis pour les tests : importer `parse_lang`,
`build_report`, `render_markdown`, `render_json` et passer des données
synthétiques.

⚠️ Les sorties contiennent des textes localisés du jeu original : elles sont
destinées au poste de travail (cache local, hors dépôt). Ne jamais committer
une sortie générée ni un extrait de `.LANG`.

Usage :
    python3 tools/ui_reborn_labels.py [--lang-dir DIR] [--md FILE] [--json FILE]
    python3 tools/ui_reborn_labels.py --list-screens
    python3 tools/ui_reborn_labels.py --screen vip_iap --keys-only
"""
from __future__ import annotations

import argparse
import json
import struct
import sys
from dataclasses import dataclass, field
from pathlib import Path

TERMINATOR = b"\x00\x00\x00\x1c"
DEFAULT_LANG_DIR = Path.home() / "iav-cache" / "lang"
BLOB_GLOB = "22.pak_*.bin"
DEFAULT_EN_BLOB = "22.pak_000.bin"
DEFAULT_FR_BLOB = "22.pak_001.bin"
UNCONFIRMED = "à confirmer"

# Statuts d'une clé dans un écran (ordre = gravité croissante).
STATUS_OK = "ok"
STATUS_EMPTY_EN = "empty_en"
STATUS_EMPTY_FR = "empty_fr"
STATUS_EMPTY_BOTH = "empty_both"
STATUS_MISSING_EN = "missing_en"
STATUS_MISSING_FR = "missing_fr"
STATUS_MISSING_BOTH = "missing_both"
PROBLEM_STATUSES = (
    STATUS_EMPTY_EN,
    STATUS_EMPTY_FR,
    STATUS_EMPTY_BOTH,
    STATUS_MISSING_EN,
    STATUS_MISSING_FR,
    STATUS_MISSING_BOTH,
)


def _keys(text: str) -> list[str]:
    """Découpe une liste de clés écrite sur plusieurs lignes."""
    return text.split()


# Catalogue par écran : clés observées dans les blobs `.LANG` du cache local
# (`22.pak_000.bin` / `22.pak_001.bin`) et familles de clés agrégées par
# préfixe. Toute clé non résolue à l'exécution ressort en « à confirmer ».
SCREENS: list[dict] = [
    {
        "id": "hud_village",
        "title": "HUD village",
        "captures": "#1, #2, #3, #5, #21, #26",
        "notes": "Barre supérieure, colonne latérale, tiroir de filtre et popup de contexte.",
        "keys": _keys(
            """
            MessageHUD_Name MessageHUD_Quest MessageHUD_Tools MessageHUD_Tools_Shop
            MessageHUD_Tools_Breeding MessageHUD_Tools_Collection MessageHUD_Tools_Social
            MessageHUD_Tools_IGP MessageHUD_Tools_Customize MessageHUD_Tools_Menu
            MessageHUD_Notification_New_Message MessageHUD_Notification_New_Neighbor
            MainCollectButton MainCollect_From_All MainRushCollectTimer MainRushAll
            MainConfirmPayToSkip MainLostBaby_FindNow
            MessageContextButtonMove MessageContextButtonPutAway MessageContextButtonBuy
            MessageContextButtonCollection MessageContextButtonChangeHabitat
            MessageContextButtonBabyRecover MessageContextButtonMinigameKungFuScrat
            MessageContextButtonPlayMovie MessageContextButtonComplete
            MessageContextButtonTimer Achievement_Popup_Complete
            """
        ),
        "families": ["MessageHUD_", "MessageContextButton"],
    },
    {
        "id": "boutique",
        "title": "Boutique (STUFF)",
        "captures": "#6, #7, #8, #9",
        "notes": "Onglets de catégories, prix, états verrouillé/soldé, extensions de terrain.",
        "keys": _keys(
            """
            Mainstore_category_new Mainstore_category_animals Mainstore_category_fun
            Mainstore_category_decoration Mainstore_category_habitat
            Mainstore_category_holiday Mainstore_category_social
            Mainstore_category_special Mainstore_category_vip
            MarketBuyWithCoins MarketBuyWithCash MarketBuyWithHearts
            MarketNeedMoreCoins MarketNeedMoreCash MarketUnlocked
            MarketItemUnlockLevel MarketItemSoldOut MarketDecoration_Desc_Line2
            MarketBusiness_Desc_Line2 MarketHoliday_NotEnoughTokens
            MarketHoliday_TimeLeft MessageSocialCurrency_NeedMore MainMiscBuy
            MessageLandExpansionConfirm MainLand_Expansion_Confirmation
            MainHelp_Resources_Coins_Title MainHelp_Resources_Cash_Title
            MainHelp_Resources_Reputation_Title MessageCoppa_Confirm
            """
        ),
        "families": ["Mainstore_category_", "Market"],
    },
    {
        "id": "inventaire",
        "title": "Inventaire",
        "captures": "#15",
        "notes": "Titre d'onglet, pose d'objet, vente, cadeaux reçus dans l'inventaire.",
        "keys": _keys(
            """
            MessageInventory_Title MessageGoto_Inventory MainLottery_Button_Place
            MessageSell MessageSellItemConfirm MainItem_World
            MainHolidayGift_InboxMessageInventory MainHolidayGift_NotEnoughSpace
            MainHolidayGift_PlaceGiftHint MainHolidayGift_PlaceGiftRewardPopup
            MessageCashConfirmYes MessageCashConfirmCancel
            """
        ),
        "families": ["MainHolidayGift_"],
    },
    {
        "id": "collections",
        "title": "Collections",
        "captures": "#16",
        "notes": "Onglet COLLECTIONS, récompenses et popup de collection terminée.",
        "keys": _keys(
            """
            Collection_Collect_01_Name Collection_Collect_01_Desc
            Collection_Collect_02_Name Collection_Collect_02_Desc
            MarketCollectionReward MarketCollectionReward_Reward
            MessageCollectionComplete_Title MessageCollectionComplete_Desc
            MessageCollectionComplete_Reward MessageCollectionComplete_Button_OK
            MessageCollectionComplete_Button_Share MessageCollectionItemLocked
            MessageCollection_Title
            """
        ),
        "families": ["Collection_Collect_", "MessageCollectionComplete_"],
    },
    {
        "id": "nurserie",
        "title": "Nurserie",
        "captures": "#10, #11, #12, #13",
        "notes": "Nids, compteurs de familles, minuteries, éclosion, bébés perdus.",
        "keys": _keys(
            """
            MessageBreedingMenu_Title MessageBreedingMenu_Button_Breed
            MessageBreedingMenu_Button_Place MessageBreedingMenu_Button_Unlock
            MessageBreedingMenu_Button_Heal MessageBreedingMenu_Info1
            MessageBreedingMenu_Info2 MessageBreedingMenu_Families
            MessageBreedingMenu_Available MessageBreedingMenu_UntilRdy
            MessageBreedingMenu_TimeTilSick MessageBreedingMenu_Instant
            MessageBreedingMenu_AskInstant MessageBreedingMenu_Unlock1
            MessageBreedingMenu_Unlock2 MessageBreedingMenu_Abandon
            MessageBreedingMenu_Full MessageBreedingMenu_Full2
            MessageBreedingMenu_NoFamilies MessageBreedingMenu_NoFamily
            MessageBreedingMenu_NoRoom MessageBreedingMenu_NeedAdult
            MessageBreedingMenu_Desc MessageBreedingMenu_GotSick
            MessageBreedingMenu_GotSick2 MessageBreedingMenu_EggHatching_Info
            MessageBreedingMenu_EggHatching_Success
            MessageBreedingMenu_EggHatching_Success2
            MarketHatch_BeforeLost MarketHatch_MoreFamily MarketHatch_OneMoreBaby
            MarketHatch_OpenNestFill MarketHatch_RetrieveBoth
            MarketHatch_RetrieveDino MarketHatch_RetrieveIce MessageOpenNest
            MessageContextButtonBabyReady MessageContextButtonBabyBreedInProg
            """
        ),
        "families": ["MessageBreedingMenu_", "MarketHatch_"],
    },
    {
        "id": "carte_social",
        "title": "Carte du monde / social",
        "captures": "#28",
        "notes": "Carte des amis, visite, invitation, cadeaux et demandes d'amis.",
        "keys": _keys(
            """
            Network_WorldMap_Title Network_WorldMap_Friends Network_WorldMap_Home
            Network_WorldMap_MyColony Network_WorldMap_Invite
            Network_WorldMap_InviteFriends Network_WorldMap_Visit
            Network_WorldMap_VisitFriends Network_WorldMap_VisitNPC
            Network_WorldMap_RandomNPC Network_WorldMap_PlayerLevel
            Network_WorldMap_Next Network_WorldMap_Ellipsis MessageFriendsTitle
            MessageFriendTitle MessageAddedNewFriend MessageFriendRequest1
            MessageFriendRequest2 MessageFriendResponse MessageSentFriendGift
            MessageSentFriendGift2 MessageSentFriendGiftShort
            MessageAllFriendsGivenGift MessageMessageGiftAllPopup
            MessageLoadingFriends Network_ConfirmRemoveFriend MessageVisitConfirm
            MessageSocialVillageNotAvailable MessageSocialCurrency_Info_WorldMap
            """
        ),
        "families": ["Network_WorldMap_", "MessageFriend", "MessageSentFriendGift"],
    },
    {
        "id": "mini_jeux",
        "title": "Mini-jeux",
        "captures": "#14, #27",
        "notes": "Kung Fu Scrat, Sid's Egg Rescue, résumés et tutoriels de mini-jeu.",
        "keys": _keys(
            """
            Minigame_KungFuScrat_Tuto_Title Minigame_KungFuScrat_Tuto_Content1
            Minigame_KungFuScrat_Tuto_Content2 Minigame_KungFuScrat_Tuto_Content3
            Minigame_KungFuScrat_Tuto_Play Minigame_KungFuScrat_Tuto_Practice
            Minigame_KungFuScrat_Tuto_PayAcorn Minigame_KungFuScrat_Tuto_PayToken
            Minigame_KungFuScrat_Tuto_TokenHelp Minigame_KungFuScrat_Tuto_SpecialPrize
            Minigame_KungFuScrat_Tuto_ExclusivePrize Minigame_KungFuScrat_Pause
            Minigame_KungFuScrat_Win_Title Minigame_KungFuScrat_Win_Content1
            Minigame_KungFuScrat_Win_Content2 Minigame_KungFuScrat_Win_Content3
            Minigame_KungFuScrat_Win_Subtitle2 Minigame_KungFuScrat_Win_Button_Continue
            Minigame_KungFuScrat_Lose_Content Minigame_KungFuScrat_Lose_Button_Rertry
            Minigame_KungFuScrat_Lose_Button_Later Minigame_KungFuScrat_Jackpot_Title
            Minigame_KungFuScrat_Jackpot_Button_Share Minigame_KungFuScrat_PlayLabel
            Minigame_KungFuScrat_Reward Minigame_SidseggRescue
            Minigame_SidDivingInstructions1 Minigame_SidDivingInstructions2
            Minigame_SidDivingUnlockMessage Minigame_SwipeCollect_Summary_Title
            Minigame_SwipeCollect_Summary_Continue
            """
        ),
        "families": ["Minigame_"],
    },
    {
        "id": "pause_options",
        "title": "Pause / options",
        "captures": "aucune capture dédiée (menu in-game non capturé)",
        "notes": "Menu de pause, réglages, aide, compte, confirmations de sortie.",
        "keys": _keys(
            """
            MainIGM MainOptions MainResume MainQuit MainSettings MainSound
            MainSoundEffects MainMusic MainNotifications MainLanguage MainReset
            MainResetGameConfirmation MainSkipTut MainAbout MainHelp
            MainCustomerSupport MainPrivacyPolicy MainTermsOfUse MainPromoCode
            MainRestore MainDownload MainGLCloud_Title MainGLCloud_Help
            MainNoInternetConnection Android_Exit_Confirm MainOnLabel MainOffLabel
            MainOKLabel MainNo MainContinue_Playing_Button MainWait_Button MainRetry
            MainSkip MainDiscard MainLater MainCredits_Title MainSounds
            """
        ),
        "families": ["MainGLCloud_", "MainHelp_Category_"],
    },
    {
        "id": "vip_iap",
        "title": "VIP / achats en argent réel",
        "captures": "#17, #18, #19",
        "notes": "Panneau VIP, niveaux, avantages, paquets de pièces et de glands.",
        "keys": _keys(
            """
            VIP_Title_The VIP_Title_VIP VIP_Title_Club VIP_MemberLevel
            VIP_CurrentLevel VIP_NextLevel VIP_StartLevel VIP_Level_Bronze
            VIP_Level_Copper VIP_Level_Silver VIP_Level_Gold VIP_Level_Platinum
            VIP_Benefit_DailyRewardBonus VIP_Benefit_DiscountAnimalFamily
            VIP_Benefit_MoreAniFunCoins VIP_Benefit_ReducedTimers VIP_Benefit_NoAds
            VIP_Benefit_MaxLevel VIP_StartNow VIP_StartVIPMembership
            VIP_VIPClubAvailableAt VIP_Level_Progress VIP_MysteryBoxDesc
            VIP_MysteryBox_Open VIP_BuyAcornsIncreaseLevel MessageIAP_Main_WhichCoin
            MessageIAP_Main_WhichCash MessageIAP_Coin_Pack_1 MessageIAP_Coin_Pack_6
            MessageIAP_Cash_Pack_1 MessageIAP_Cash_Pack_6 MessageIAP_Main_Bonus_Coins
            MessageIAP_Main_Bonus_Cash MessageIAP_Main_Bonus_Percent
            MessageIAP_Main_Discount MessageIAP_Main_Button_FreeCash
            MessageIAP_Main_Button_GoToCash MessageIAP_Main_Button_GoToCoin
            MessageIAP_Popup_GetItNow MessageIAP_Popup_Complete
            MessageIAP_Popup_Failed MessageIAP_Popup_Cancelled MessageIAP_Error
            MessageIAP_NoPacks MessageIAP_Main_NeedMoreCoin
            MessageIAP_Main_NeedMoreCash IOS_IAPL_RealMoney
            MainContinue_Playing_Text MainPurchaseRemoveAds
            """
        ),
        "families": ["VIP_", "MessageIAP_"],
    },
    {
        "id": "statut_dialogue",
        "title": "Statut du village / dialogue",
        "captures": "#4, #22, #23, #24",
        "notes": "Statut du village (étoiles, catégories), niveaux, familles complètes, quêtes.",
        "keys": _keys(
            """
            MessageVillageStatus_Title MessageVillageStatus_TapHint
            MessageVillageStatus_OverallScore MessageVillageStatus_Category_Animal
            MessageVillageStatus_Category_FunBuilding
            MessageVillageStatus_Category_Decoration MessageVillageStatus_Category_Size
            MessageVillageStatus_Category_Safety
            MessageVillageStatus_Category_Reputation MessageVillageStatus_Animal
            MessageVillageStatus_Animal_Single MessageVillageStatus_Animal_Full
            MessageVillageStatus_FunBuilding MessageVillageStatus_Size
            MessageVillageStatus_Reputation MessageVillageStatus_Hint_Overall_Title
            MessageVillageStatus_Hint_Animal_Title
            MessageVillageStatus_Hint_FunBuilding_Title
            MessageVillageStatus_Hint_Size_Title MessageVillageStatus_Hint_Safety_Title
            MessageVillageStatus_Hint_Reputation_Title
            MessageVillageStatus_Hint_Decoration_Title MainLevelUp
            MessageLevelUpCongrats MessageLevelUpExclaim MessageLevelUpUnlock
            MessageLevelUp_Share MessageLevelUp_Skip MessageFamilyComplete_Title
            MessageFamilyComplete_Desc MessageFamilyComplete_Info
            MessageFamilyComplete_Button_OK MessageFamilyComplete_Button_Share
            Quest_AcceptBTN Quest_GoToBTN Quest_SkipBTN MessageCharacter_Buck
            MessageCharacter_Crash MessageCharacter_Diego MessageCharacter_Ellie
            MessageCharacter_Granny MessageCharacter_Louis MessageCharacter_Manny
            MessageCharacter_Peaches MessageCharacter_Sid Quest_Reward
            """
        ),
        "families": ["MessageVillageStatus_", "MessageFamilyComplete_", "Dialog_"],
    },
    {
        "id": "titre_chargement",
        "title": "Écran titre / chargement",
        "captures": "aucune capture dédiée (écran titre non capturé)",
        "notes": "Phase de chargement puis écran titre (SNS_Game_Title, MainContinue).",
        "keys": _keys(
            """
            MainMiscLoading MainMiscTapToCont SNS_Game_Title MainContinue
            """
        ),
        "families": ["SNS_", "MainMisc"],
    },
    {
        "id": "navigation",
        "title": "Navigation et libellés génériques",
        "captures": "toutes captures (boutons de navigation des panneaux)",
        "notes": "Commandes prev/back partagées par plusieurs écrans et repli générique.",
        "keys": _keys(
            """
            MainButtonPrevious MainHelp_Button_Back MessageQuestionMark
            """
        ),
        "families": ["MainButton", "MessageQuestion"],
    },
]


@dataclass
class LangFile:
    """Contenu d'un blob `.LANG` (clé → texte) et compteurs de santé."""

    path: Path
    entries: dict[str, str] = field(default_factory=dict)
    duplicates: int = 0
    suspect: int = 0

    @property
    def empty_keys(self) -> list[str]:
        return [k for k, v in self.entries.items() if not v.strip()]


def parse_lang(data: bytes) -> tuple[dict[str, str], int, int]:
    """Décode un blob `.LANG` Gameloft (big-endian).

    Retourne `(clés, doublons, suspects)` : `doublons` compte les clés déjà
    vues (la première valeur est conservée), `suspects` les textes dont les
    octets UTF-8 n'ont pas survécu au décodage. Le parseur suit
    celui de `tools/lang_extract.py` et s'arrête proprement sur données
    tronquées ou terminateur `00 00 00 1c`.
    """
    entries: dict[str, str] = {}
    duplicates = 0
    suspect = 0
    pos = 0
    n = len(data)
    while pos + 8 <= n:
        id_len = struct.unpack_from(">H", data, pos)[0]
        pos += 2
        if id_len == 0 or pos + id_len + 2 > n:
            break
        key = data[pos : pos + id_len].decode("latin1", "ignore")
        pos += id_len
        text_len = struct.unpack_from(">H", data, pos)[0]
        pos += 2
        raw_text = data[pos : pos + text_len]
        text = raw_text.decode("utf-8", "ignore")
        pos += text_len
        if pos + 4 > n:
            break
        pos += 4  # section
        # Octets non UTF-8 supprimés au décodage → texte suspect.
        if text.encode("utf-8") != raw_text:
            suspect += 1
        if key in entries:
            duplicates += 1
        else:
            entries[key] = text
        if data[pos : pos + 4] == TERMINATOR:
            break
    return entries, duplicates, suspect


def load_lang(path: Path) -> LangFile:
    """Charge un blob `.LANG` depuis le disque."""
    entries, duplicates, suspect = parse_lang(Path(path).read_bytes())
    return LangFile(Path(path), entries, duplicates, suspect)


def _key_status(en: dict[str, str], fr: dict[str, str], key: str) -> str:
    in_en = key in en
    in_fr = key in fr
    if not in_en and not in_fr:
        return STATUS_MISSING_BOTH
    if not in_en:
        return STATUS_MISSING_EN
    if not in_fr:
        return STATUS_MISSING_FR
    en_empty = not en[key].strip()
    fr_empty = not fr[key].strip()
    if en_empty and fr_empty:
        return STATUS_EMPTY_BOTH
    if en_empty:
        return STATUS_EMPTY_EN
    if fr_empty:
        return STATUS_EMPTY_FR
    return STATUS_OK


def _family_stats(prefix: str, en: dict[str, str], fr: dict[str, str]) -> dict:
    keys = sorted(k for k in en if k.startswith(prefix))
    return {
        "prefix": prefix,
        "keys_en": len(keys),
        "empty_en": sum(1 for k in keys if not en[k].strip()),
        "empty_fr": sum(1 for k in keys if k in fr and not fr[k].strip()),
        "keys_fr": sum(1 for k in keys if k in fr),
        "missing_fr": sum(1 for k in keys if k not in fr),
        "keys": keys,
    }


def build_report(
    en: LangFile,
    fr: LangFile,
    screens: list[dict] | None = None,
    lang_dir: Path | None = None,
) -> dict:
    """Construit l'inventaire complet (dict sérialisable en JSON)."""
    screens = SCREENS if screens is None else screens
    en_map, fr_map = en.entries, fr.entries
    screen_reports = []
    totals = {"keys": 0, "ok": 0, "problem": 0}
    for screen in screens:
        rows = []
        for key in screen.get("keys", []):
            status = _key_status(en_map, fr_map, key)
            present = key in en_map and key in fr_map
            rows.append(
                {
                    "key": key,
                    "status": status,
                    "en": en_map.get(key),
                    "fr": fr_map.get(key),
                    "provenance": (
                        f"{en.path.name} + {fr.path.name}" if present else UNCONFIRMED
                    ),
                }
            )
        missing = [r["key"] for r in rows if r["status"].startswith("missing")]
        empty = [r["key"] for r in rows if r["status"].startswith("empty")]
        totals["keys"] += len(rows)
        totals["problem"] += len(missing) + len(empty)
        totals["ok"] += sum(1 for r in rows if r["status"] == STATUS_OK)
        screen_reports.append(
            {
                "id": screen.get("id", ""),
                "title": screen.get("title", screen.get("id", "")),
                "captures": screen.get("captures", ""),
                "notes": screen.get("notes", ""),
                "rows": rows,
                "missing": missing,
                "empty": empty,
                "families": [
                    _family_stats(prefix, en_map, fr_map)
                    for prefix in screen.get("families", [])
                ],
            }
        )
    return {
        "tool": "tools/ui_reborn_labels.py",
        "lang_dir": str(lang_dir) if lang_dir else None,
        "sources": {
            name: {
                "blob": langfile.path.name,
                "entries": len(langfile.entries),
                "empty": len(langfile.empty_keys),
                "duplicates": langfile.duplicates,
                "suspect": langfile.suspect,
            }
            for name, langfile in (("en", en), ("fr", fr))
        },
        "summary": {
            "screens": len(screen_reports),
            "keys": totals["keys"],
            "ok": totals["ok"],
            "problems": totals["problem"],
        },
        "screens": screen_reports,
    }


def _md_cell(value: str | None) -> str:
    if value is None:
        return "—"
    if value == "":
        return "(vide)"
    text = value.replace("\r", " ").replace("\n", " ").replace("\t", " ")
    return text.replace("|", "\\|").replace("`", "'")


def render_markdown(report: dict, keys_only: bool = False) -> str:
    """Rend l'inventaire en Markdown (tableaux par écran)."""
    out: list[str] = []
    out.append("# Inventaire `.LANG` par écran (sortie tools/ui_reborn_labels.py)")
    out.append("")
    out.append(
        "> Généré localement depuis le cache hors dépôt ; ne pas committer "
        "(textes localisés du jeu original)."
    )
    out.append("")
    src = report.get("sources", {})
    out.append("| Blob | Entrées | Textes vides | Doublons | Suspects |")
    out.append("|---|---|---|---|---|")
    for side in ("en", "fr"):
        info = src.get(side)
        if not info:
            continue
        out.append(
            f"| {info['blob']} | {info['entries']} | {info['empty']} | "
            f"{info['duplicates']} | {info['suspect']} |"
        )
    out.append("")
    summary = report.get("summary", {})
    out.append(
        f"Écrans : {summary.get('screens', 0)} — clés listées : "
        f"{summary.get('keys', 0)} — OK : {summary.get('ok', 0)} — "
        f"problèmes (absentes ou vides) : {summary.get('problems', 0)}"
    )
    for screen in report.get("screens", []):
        out.append("")
        out.append(f"## {screen['title']} (`{screen['id']}`)")
        out.append("")
        if screen.get("notes"):
            out.append(screen["notes"])
            out.append("")
        if screen.get("captures"):
            out.append(f"Captures : {screen['captures']}")
            out.append("")
        if keys_only:
            out.append("| Clé | Statut | Provenance |")
            out.append("|---|---|---|")
            for row in screen["rows"]:
                out.append(
                    f"| `{row['key']}` | {row['status']} | {row['provenance']} |"
                )
        else:
            out.append("| Clé | EN | FR | Statut | Provenance |")
            out.append("|---|---|---|---|---|")
            for row in screen["rows"]:
                out.append(
                    f"| `{row['key']}` | {_md_cell(row['en'])} | "
                    f"{_md_cell(row['fr'])} | {row['status']} | {row['provenance']} |"
                )
        if screen["missing"] or screen["empty"]:
            out.append("")
            if screen["missing"]:
                out.append(
                    "Clés absentes : " + ", ".join(f"`{k}`" for k in screen["missing"])
                )
            if screen["empty"]:
                out.append(
                    "Textes vides : " + ", ".join(f"`{k}`" for k in screen["empty"])
                )
        for family in screen.get("families", []):
            out.append("")
            out.append(
                f"Famille `{family['prefix']}` : {family['keys_en']} clés EN "
                f"({family['empty_en']} vides), {family['keys_fr']} clés FR "
                f"({family['missing_fr']} absentes, {family['empty_fr']} vides)."
            )
    out.append("")
    return "\n".join(out)


def render_json(report: dict) -> str:
    """Rend l'inventaire en JSON indenté."""
    return json.dumps(report, ensure_ascii=False, indent=1) + "\n"


def has_problems(report: dict) -> bool:
    """Vrai si au moins une clé listée est absente ou vide."""
    return any(
        row["status"] in PROBLEM_STATUSES
        for screen in report.get("screens", [])
        for row in screen["rows"]
    )


def select_screens(screen_ids: list[str] | None) -> list[dict]:
    """Filtre le catalogue par identifiants d'écran (ordre conservé)."""
    if not screen_ids:
        return SCREENS
    wanted = set(screen_ids)
    return [s for s in SCREENS if s["id"] in wanted]


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "lang_dir",
        nargs="?",
        default=None,
        help=f"dossier des blobs .LANG (défaut : {DEFAULT_LANG_DIR})",
    )
    parser.add_argument(
        "--lang-dir",
        dest="lang_dir_opt",
        default=None,
        help="idem, sous forme d'option",
    )
    parser.add_argument("--en-blob", default=DEFAULT_EN_BLOB)
    parser.add_argument("--fr-blob", default=DEFAULT_FR_BLOB)
    parser.add_argument("--md", default=None, help="écrit le Markdown dans ce fichier")
    parser.add_argument("--json", dest="json_path", default=None, help="écrit le JSON")
    parser.add_argument(
        "--screen", action="append", default=None, help="restreint à un écran (répétable)"
    )
    parser.add_argument("--keys-only", action="store_true", help="Markdown sans textes")
    parser.add_argument("--list-screens", action="store_true", help="liste les écrans")
    parser.add_argument(
        "--strict", action="store_true", help="code retour 1 si clé absente ou vide"
    )
    args = parser.parse_args(argv)

    if args.list_screens:
        for screen in SCREENS:
            print(f"{screen['id']}\t{screen['title']}")
        return 0

    lang_dir = Path(args.lang_dir_opt or args.lang_dir or DEFAULT_LANG_DIR)
    en_path = lang_dir / args.en_blob
    fr_path = lang_dir / args.fr_blob
    if not en_path.is_file() or not fr_path.is_file():
        print(
            f"Blob .LANG introuvable dans {lang_dir} "
            f"({args.en_blob} / {args.fr_blob}). Cache local absent ?",
            file=sys.stderr,
        )
        return 2

    screens = select_screens(args.screen)
    if not screens:
        print("Écran inconnu : " + ", ".join(args.screen or []), file=sys.stderr)
        return 2

    report = build_report(load_lang(en_path), load_lang(fr_path), screens, lang_dir)
    markdown = render_markdown(report, keys_only=args.keys_only)
    payload = render_json(report)
    if args.md:
        Path(args.md).write_text(markdown, encoding="utf-8")
    if args.json_path:
        Path(args.json_path).write_text(payload, encoding="utf-8")
    if not args.md and not args.json_path:
        print(markdown, end="")

    summary = report["summary"]
    print(
        f"{summary['screens']} écran(s), {summary['keys']} clé(s), "
        f"{summary['ok']} OK, {summary['problems']} problème(s) "
        f"(source: {lang_dir})",
        file=sys.stderr,
    )
    if args.strict and has_problems(report):
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
