//! Structural probes from docs/validation/01–11. Only the HUD has measured boxes.
use super::{Action, Node, Scene};
use crate::Hud;
use Node::{Column, Panel, Row};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Title,
    Loading,
    Village,
    Shop,
    Quests,
    Nursery,
    Collections,
    Achievements,
    Help,
    Guide,
    Options,
    Vip,
    Events,
    VillageStatus,
    MiniGames,
}

fn text(key: &str) -> Node {
    Node::Text(key.into())
}
fn sprite(key: &str) -> Node {
    Node::Sprite(key.into())
}
fn command(key: &str) -> Node {
    Node::button(key, Action::Command(key.into()))
}
fn link(key: &str, screen: Screen) -> Node {
    Node::button(key, Action::Open(screen))
}

impl Screen {
    pub const ALL: [Self; 15] = [
        Self::Title,
        Self::Loading,
        Self::Village,
        Self::Shop,
        Self::Quests,
        Self::Nursery,
        Self::Collections,
        Self::Achievements,
        Self::Help,
        Self::Guide,
        Self::Options,
        Self::Vip,
        Self::Events,
        Self::VillageStatus,
        Self::MiniGames,
    ];

    /// Editable diagnostic tree. Labels are technical roles or localization keys.
    /// Replace sample rows with application data before compiling a custom scene.
    pub fn layout(self) -> Node {
        use Screen::*;
        let page = |title: &str, body: Node| {
            Panel(vec![Column(vec![
                text(title),
                body,
                Node::button("back", Action::Back),
            ])])
        };
        let menu = |keys: &[&str]| Column(keys.iter().copied().map(command).collect());
        match self {
            Title => Panel(vec![
                sprite("background"),
                Column(vec![
                    sprite("logo"),
                    text("SNS_Game_Title"),
                    link("MainContinue", Village),
                ]),
            ]),
            Loading => Panel(vec![Column(vec![
                text("MainMiscLoading"),
                text("MainDownload"),
                command("MainRetry"),
            ])]),
            Village => Panel(vec![
                sprite("terrain"),
                link("village", VillageStatus).at(Hud::TopBar.rect()),
                link("VIP", Vip).at(Hud::Vip.rect()),
                link("goals", Quests).at(Hud::Goals.rect()),
                link("stuff", Shop).at(Hud::Stuff.rect()),
                sprite("badge").at(Hud::Badge.rect()),
            ]),
            Shop => page(
                "shop",
                Column(vec![
                    Row([
                        "decoration",
                        "special",
                        "new",
                        "animals",
                        "attractions",
                        "friends",
                        "habitats",
                        "seasonal",
                        "vip",
                    ]
                    .map(command)
                    .into()),
                    Row(vec![
                        sprite("item"),
                        text("name"),
                        text("price"),
                        command("info"),
                        command("buy"),
                    ]),
                ]),
            ),
            Quests => page(
                "quests",
                Column(vec![
                    menu(&["available", "active", "completed"]),
                    Row(vec![text("tasks"), text("progress"), command("reward")]),
                ]),
            ),
            Nursery => page(
                "MessageBreedingMenu_Title",
                Row((0..3)
                    .map(|i| {
                        let key = format!("slot-{i}");
                        Node::Button {
                            label: key.clone(),
                            action: Action::Command(key),
                            enabled: i == 0,
                        }
                    })
                    .collect()),
            ),
            Collections => page(
                "MessageCollection_Title",
                Column(vec![
                    command("collection"),
                    Row((0..4).map(|_| sprite("animal")).collect()),
                    command("reward"),
                ]),
            ),
            Achievements => page(
                "achievements",
                Row(vec![
                    sprite("state"),
                    command("achievement"),
                    text("progress"),
                ]),
            ),
            Help => page(
                "help",
                Column(vec![link("MainHelp", Guide), link("MainOptions", Options)]),
            ),
            Guide => page("MainHelp", menu(&["previous", "next"])),
            Options => page("MainOptions", menu(&["MainSounds", "MainLanguage"])),
            Vip => page(
                "vip",
                Column(vec![
                    text("tier"),
                    text("progress"),
                    command("benefits"),
                    link("events", Events),
                ]),
            ),
            Events => page(
                "events",
                menu(&["daily-bonus", "daily-challenge", "community"]),
            ),
            VillageStatus => page(
                "MessageVillageStatus_Title",
                Column(vec![
                    command("name"),
                    Row([
                        "animal",
                        "safety",
                        "fun",
                        "size",
                        "reputation",
                        "decoration",
                    ]
                    .map(text)
                    .into()),
                    command("social"),
                ]),
            ),
            MiniGames => page("mini-games", menu(&["combo", "dive", "dino", "lottery"])),
        }
    }

    pub fn scene(self) -> Scene {
        Scene::new(self, self.layout())
    }
}
