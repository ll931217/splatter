pub struct Game {
    pub id: &'static str,
    pub name: &'static str,
    pub genre: &'static str,
    pub site: &'static str,
    pub forums: &'static str,
    pub image: &'static [u8],
}

// The desktop client's shortcut arguments are conventions, not a Blizzard Web API.
pub const GAMES: [Game; 6] = [
    Game {
        id: "WoW",
        name: "World of Warcraft",
        genre: "MMORPG",
        site: "https://worldofwarcraft.blizzard.com/",
        forums: "https://us.forums.blizzard.com/en/wow/",
        image: include_bytes!("../assets/games/wow.jpg"),
    },
    Game {
        id: "Fen",
        name: "Diablo IV",
        genre: "Action RPG",
        site: "https://diablo4.blizzard.com/",
        forums: "https://us.forums.blizzard.com/en/d4/",
        image: include_bytes!("../assets/games/diablo.jpg"),
    },
    Game {
        id: "Pro",
        name: "Overwatch",
        genre: "Team-based shooter",
        site: "https://overwatch.blizzard.com/",
        forums: "https://us.forums.blizzard.com/en/overwatch/",
        image: include_bytes!("../assets/games/overwatch.jpg"),
    },
    Game {
        id: "WTCG",
        name: "Hearthstone",
        genre: "Strategy card game",
        site: "https://hearthstone.blizzard.com/",
        forums: "https://us.forums.blizzard.com/en/hearthstone/",
        image: include_bytes!("../assets/games/hearthstone.jpg"),
    },
    Game {
        id: "S2",
        name: "StarCraft II",
        genre: "Real-time strategy",
        site: "https://starcraft2.blizzard.com/",
        forums: "https://us.forums.blizzard.com/en/sc2/",
        image: include_bytes!("../assets/games/starcraft.jpg"),
    },
    Game {
        id: "Hero",
        name: "Heroes of the Storm",
        genre: "Team-based strategy",
        site: "https://heroesofthestorm.blizzard.com/",
        forums: "https://us.forums.blizzard.com/en/heroes/",
        image: include_bytes!("../assets/games/heroes.jpg"),
    },
];
