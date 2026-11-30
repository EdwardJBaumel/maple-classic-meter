use std::collections::{HashMap, HashSet, VecDeque};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonsterInfo {
    pub name: String,
    pub level: u8,
    pub hp: u32,
    pub exp: u32,
    pub avoid: u32,
    pub undead: bool,
    pub weak_elements: Vec<String>,
    pub drops: Vec<String>,
    pub spawn_maps: Vec<String>,
    pub acc_for_100_hit: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapInfo {
    pub name: String,
    pub region: String,
    pub monsters: Vec<String>,
    pub npcs: Vec<String>,
    pub portals: Vec<String>,
    pub terrain: String,
    pub route_from_current: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestRequirement {
    pub item_name: String,
    pub qty: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestInfo {
    pub id: String,
    pub name: String,
    pub min_level: u8,
    pub npc: String,
    pub region: String,
    pub requirements: Vec<QuestRequirement>,
    pub reward: String,
    pub completed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpotRecommendation {
    pub map_name: String,
    pub region: String,
    pub primary_mob: String,
    pub mob_level: u8,
    pub mob_exp: u32,
    pub acc_needed: u32,
    pub terrain: String,
    pub reason: String,
    pub score: i32,
    pub route_from_current: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapBuddyResponse {
    pub monsters: Vec<MonsterInfo>,
    pub maps: Vec<MapInfo>,
    pub quests: Vec<QuestInfo>,
    pub for_you: Vec<SpotRecommendation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EtcQuestUsage {
    pub quest_id: String,
    pub quest_name: String,
    pub min_level: u8,
    pub qty: u32,
    pub completed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafeSellItem {
    pub item_name: String,
    pub dropped_by: String,
    pub npc_price: u32,
    pub total_needed: u32,
    pub remaining_needed: u32,
    pub safe_to_sell: bool,
    pub usages: Vec<EtcQuestUsage>,
}

struct StaticMob {
    name: &'static str,
    level: u8,
    hp: u32,
    exp: u32,
    avoid: u32,
    undead: bool,
    weak: &'static [&'static str],
    drops: &'static [&'static str],
}

struct StaticMap {
    name: &'static str,
    region: &'static str,
    mobs: &'static [&'static str],
    npcs: &'static [&'static str],
    portals: &'static [&'static str],
    terrain: &'static str,
}

struct StaticQuest {
    id: &'static str,
    name: &'static str,
    min_level: u8,
    npc: &'static str,
    region: &'static str,
    reqs: &'static [(&'static str, u32)],
    reward: &'static str,
}

struct StaticEtc {
    item_name: &'static str,
    dropped_by: &'static str,
    npc_price: u32,
}

const STATIC_MOBS: &[StaticMob] = &[
    StaticMob {
        name: "Green Mushroom",
        level: 15,
        hp: 250,
        exp: 26,
        avoid: 5,
        undead: false,
        weak: &[],
        drops: &["Green Mushroom Cap", "Pan Lid", "Overall DEX 10%"],
    },
    StaticMob {
        name: "Bubbling",
        level: 15,
        hp: 240,
        exp: 26,
        avoid: 10,
        undead: false,
        weak: &["Lightning"],
        drops: &["Bubbling's Huge Bubble", "Squishy Liquid"],
    },
    StaticMob {
        name: "Axe Stump",
        level: 17,
        hp: 300,
        exp: 30,
        avoid: 5,
        undead: false,
        weak: &["Fire"],
        drops: &["Tree Branch", "Firewood"],
    },
    StaticMob {
        name: "Horny Mushroom",
        level: 22,
        hp: 300,
        exp: 35,
        avoid: 7,
        undead: false,
        weak: &[],
        drops: &["Horny Mushroom Cap", "Steel Shield"],
    },
    StaticMob {
        name: "Dark Axe Stump",
        level: 22,
        hp: 550,
        exp: 42,
        avoid: 8,
        undead: false,
        weak: &["Fire"],
        drops: &["Stump's Teardrop", "Dark Tree Branch", "Firewood"],
    },
    StaticMob {
        name: "Zombie Mushroom",
        level: 24,
        hp: 500,
        exp: 42,
        avoid: 7,
        undead: true,
        weak: &["Holy"],
        drops: &["Zombie Mushroom's Charm", "Claw ATK 60%"],
    },
    StaticMob {
        name: "Wild Boar",
        level: 25,
        hp: 550,
        exp: 42,
        avoid: 8,
        undead: false,
        weak: &[],
        drops: &["Wild Boar's Tooth", "Animal Skin"],
    },
    StaticMob {
        name: "Evil Eye",
        level: 27,
        hp: 720,
        exp: 50,
        avoid: 10,
        undead: false,
        weak: &[],
        drops: &["Evil Eye Tail", "Overall INT 10%"],
    },
    StaticMob {
        name: "Jr. Necki",
        level: 21,
        hp: 270,
        exp: 35,
        avoid: 25,
        undead: false,
        weak: &[],
        drops: &["Jr. Necki Skin", "Overall DEX 60%"],
    },
    StaticMob {
        name: "Fire Boar",
        level: 32,
        hp: 1000,
        exp: 60,
        avoid: 10,
        undead: false,
        weak: &["Ice"],
        drops: &["Fire Boar's Tooth", "Shoes Jump 10%"],
    },
    StaticMob {
        name: "Curse Eye",
        level: 35,
        hp: 1260,
        exp: 70,
        avoid: 12,
        undead: false,
        weak: &[],
        drops: &["Curse Eye Tail", "Gloves ATK 60%"],
    },
    StaticMob {
        name: "Jr. Wraith",
        level: 35,
        hp: 1200,
        exp: 70,
        avoid: 15,
        undead: true,
        weak: &["Holy", "Fire"],
        drops: &["Tablecloth", "Helmet INT 60%"],
    },
    StaticMob {
        name: "Lorang",
        level: 37,
        hp: 1650,
        exp: 80,
        avoid: 15,
        undead: false,
        weak: &["Lightning"],
        drops: &["Lorang Claw", "Kumbi Throwing-Stars"],
    },
    StaticMob {
        name: "Zombie Lupin",
        level: 40,
        hp: 1800,
        exp: 90,
        avoid: 16,
        undead: true,
        weak: &["Holy"],
        drops: &["Cursed Doll", "Claw ATK 10%"],
    },
    StaticMob {
        name: "Aqumander",
        level: 44,
        hp: 2250,
        exp: 98,
        avoid: 16,
        undead: false,
        weak: &["Lightning"],
        drops: &["Salamander Scale", "Mana Elixir"],
    },
    StaticMob {
        name: "Echopus",
        level: 46,
        hp: 2550,
        exp: 107,
        avoid: 18,
        undead: false,
        weak: &["Lightning"],
        drops: &["Echopus Tentacle", "Kumbi Throwing-Stars", "Cape LUK 60%"],
    },
    StaticMob {
        name: "Wraith",
        level: 48,
        hp: 2600,
        exp: 120,
        avoid: 20,
        undead: true,
        weak: &["Holy", "Fire"],
        drops: &["Big Tablecloth", "Shield DEF 60%"],
    },
    StaticMob {
        name: "Clang",
        level: 48,
        hp: 2900,
        exp: 118,
        avoid: 18,
        undead: false,
        weak: &["Lightning"],
        drops: &["Clang Claw", "Crossbow ATK 60%"],
    },
    StaticMob {
        name: "Duskmander",
        level: 50,
        hp: 3200,
        exp: 133,
        avoid: 20,
        undead: false,
        weak: &["Ice", "Holy"],
        drops: &["Dusk Tail", "Ilbi Throwing-Stars"],
    },
    StaticMob {
        name: "Drake",
        level: 50,
        hp: 3200,
        exp: 135,
        avoid: 20,
        undead: false,
        weak: &[],
        drops: &["Drake Skull", "Dragon Skin", "Steely Throwing-Knives"],
    },
    StaticMob {
        name: "Coolie Zombie",
        level: 57,
        hp: 4500,
        exp: 190,
        avoid: 22,
        undead: true,
        weak: &["Holy", "Fire"],
        drops: &["Zombie's Lost Tooth", "Dead Mine Scroll"],
    },
    StaticMob {
        name: "Dark Stone Golem",
        level: 58,
        hp: 5200,
        exp: 210,
        avoid: 18,
        undead: false,
        weak: &["Holy"],
        drops: &["Dark Stone Golem Rubble", "Gloves ATK 10%"],
    },
    StaticMob {
        name: "Tauromacis",
        level: 70,
        hp: 13000,
        exp: 270,
        avoid: 25,
        undead: false,
        weak: &["Ice"],
        drops: &["Tauromacis Horn", "Ilbi Throwing-Stars"],
    },
];

const STATIC_MAPS: &[StaticMap] = &[
    StaticMap {
        name: "Lith Harbor",
        region: "Victoria Island",
        mobs: &[],
        npcs: &["Teo", "Olaf", "Jane"],
        portals: &["Henesys", "Florina Beach"],
        terrain: "Town Safe Zone",
    },
    StaticMap {
        name: "Henesys",
        region: "Victoria Island",
        mobs: &[],
        npcs: &["Chief Stan", "Athena Pierce", "Maya", "Pia"],
        portals: &[
            "Lith Harbor",
            "Henesys Hunting Ground I",
            "Dungeon Entrance",
        ],
        terrain: "Town Safe Zone",
    },
    StaticMap {
        name: "Henesys Hunting Ground I",
        region: "Henesys",
        mobs: &["Green Mushroom", "Horny Mushroom"],
        npcs: &[],
        portals: &["Henesys", "Ellinia"],
        terrain: "Dense Multi-Plat",
    },
    StaticMap {
        name: "Ellinia",
        region: "Victoria Island",
        mobs: &[],
        npcs: &[
            "Grendel the Really Old",
            "Arwen the Fairy",
            "Betty",
            "Orbis Station",
        ],
        portals: &[
            "Henesys Hunting Ground I",
            "Tree Dungeon, Forest Up North I",
            "Forest of Lupins",
            "Orbis",
        ],
        terrain: "Town Safe Zone",
    },
    StaticMap {
        name: "Tree Dungeon, Forest Up North I",
        region: "Ellinia",
        mobs: &["Green Mushroom", "Evil Eye", "Curse Eye"],
        npcs: &[],
        portals: &["Ellinia", "Perion"],
        terrain: "Platforms / Ranged",
    },
    StaticMap {
        name: "Forest of Lupins",
        region: "Ellinia",
        mobs: &["Zombie Lupin"],
        npcs: &["Ester"],
        portals: &["Ellinia"],
        terrain: "Platforms / Ranged",
    },
    StaticMap {
        name: "Perion",
        region: "Victoria Island",
        mobs: &[],
        npcs: &["Dances with Balrog", "Manji", "Winston", "Blackbull"],
        portals: &[
            "East Rocky Mountain II",
            "Land of Wild Boar I",
            "Burnt Land I",
            "Kerning City",
        ],
        terrain: "Town Safe Zone",
    },
    StaticMap {
        name: "East Rocky Mountain II",
        region: "Perion",
        mobs: &["Axe Stump", "Dark Axe Stump"],
        npcs: &["Winston"],
        portals: &["Perion", "Tree Dungeon, Forest Up North I"],
        terrain: "Platforms / Ranged",
    },
    StaticMap {
        name: "Land of Wild Boar I",
        region: "Perion",
        mobs: &["Wild Boar"],
        npcs: &[],
        portals: &["Perion", "Burnt Land I"],
        terrain: "Flat Melee",
    },
    StaticMap {
        name: "Burnt Land I",
        region: "Perion",
        mobs: &["Fire Boar", "Dark Axe Stump"],
        npcs: &[],
        portals: &["Perion", "Land of Wild Boar I"],
        terrain: "Dense Multi-Plat",
    },
    StaticMap {
        name: "Kerning City",
        region: "Victoria Island",
        mobs: &[],
        npcs: &["Dark Lord", "Nella", "JM From tha Streetz", "Shumi"],
        portals: &[
            "Perion",
            "Line 1 <Area 1>",
            "Swamp Region",
            "Dungeon Entrance",
        ],
        terrain: "Town Safe Zone",
    },
    StaticMap {
        name: "Line 1 <Area 1>",
        region: "Kerning Subway",
        mobs: &["Bubbling", "Jr. Wraith"],
        npcs: &[],
        portals: &["Kerning City", "Line 1 <Area 2>"],
        terrain: "Flat Melee",
    },
    StaticMap {
        name: "Line 1 <Area 2>",
        region: "Kerning Subway",
        mobs: &["Jr. Wraith", "Wraith"],
        npcs: &[],
        portals: &["Line 1 <Area 1>", "Line 2 <Area 1>"],
        terrain: "Flat Melee",
    },
    StaticMap {
        name: "Line 2 <Area 1>",
        region: "Kerning Subway",
        mobs: &["Wraith"],
        npcs: &[],
        portals: &["Line 1 <Area 2>"],
        terrain: "Flat Melee",
    },
    StaticMap {
        name: "Swamp Region",
        region: "Kerning Swamp",
        mobs: &["Jr. Necki"],
        npcs: &[],
        portals: &["Kerning City"],
        terrain: "Flat Melee",
    },
    StaticMap {
        name: "Dungeon Entrance",
        region: "Victoria Island",
        mobs: &[],
        npcs: &[],
        portals: &["Henesys", "Kerning City", "Sleepywood"],
        terrain: "Transit",
    },
    StaticMap {
        name: "Sleepywood",
        region: "Victoria Dungeon",
        mobs: &[],
        npcs: &[
            "The Rememberer",
            "Chrishrama",
            "Mysterious Statue",
            "24 Hr Mobile Store",
        ],
        portals: &[
            "Dungeon Entrance",
            "Ant Tunnel I",
            "Forgotten Hollow",
            "Sleepy Dungeon IV",
        ],
        terrain: "Town Safe Zone",
    },
    StaticMap {
        name: "Ant Tunnel I",
        region: "Victoria Dungeon",
        mobs: &["Horny Mushroom", "Zombie Mushroom"],
        npcs: &[],
        portals: &["Sleepywood", "Ant Tunnel II", "Drake's Meal Table"],
        terrain: "Dense Multi-Plat",
    },
    StaticMap {
        name: "Ant Tunnel II",
        region: "Victoria Dungeon",
        mobs: &["Horny Mushroom", "Zombie Mushroom"],
        npcs: &[],
        portals: &["Ant Tunnel I", "Evil Eye Cave"],
        terrain: "Dense Multi-Plat",
    },
    StaticMap {
        name: "Evil Eye Cave",
        region: "Victoria Dungeon",
        mobs: &["Evil Eye"],
        npcs: &[],
        portals: &["Ant Tunnel II"],
        terrain: "Platforms / Ranged",
    },
    StaticMap {
        name: "Drake's Meal Table",
        region: "Victoria Dungeon",
        mobs: &["Drake"],
        npcs: &[],
        portals: &["Ant Tunnel I", "Sanctuary Entrance I"],
        terrain: "Platforms / Ranged",
    },
    StaticMap {
        name: "Sleepy Dungeon IV",
        region: "Victoria Dungeon",
        mobs: &["Dark Stone Golem"],
        npcs: &[],
        portals: &["Sleepywood", "Sanctuary Entrance I"],
        terrain: "Flat Melee",
    },
    StaticMap {
        name: "Sanctuary Entrance I",
        region: "Victoria Dungeon",
        mobs: &["Tauromacis"],
        npcs: &[],
        portals: &["Drake's Meal Table", "Sleepy Dungeon IV"],
        terrain: "Flat Melee",
    },
    StaticMap {
        name: "Forgotten Hollow",
        region: "Classic World Cavern",
        mobs: &["Aqumander", "Echopus", "Duskmander"],
        npcs: &[],
        portals: &["Sleepywood", "Lorang and Clang"],
        terrain: "Platforms / Ranged",
    },
    StaticMap {
        name: "Florina Beach",
        region: "Victoria Island",
        mobs: &[],
        npcs: &["Pison", "Riel", "Roel"],
        portals: &["Lith Harbor", "Lorang and Clang"],
        terrain: "Town Safe Zone",
    },
    StaticMap {
        name: "Lorang and Clang",
        region: "Florina Beach",
        mobs: &["Lorang", "Clang"],
        npcs: &[],
        portals: &["Florina Beach", "Forgotten Hollow"],
        terrain: "Flat Melee",
    },
    StaticMap {
        name: "Orbis",
        region: "Ossyria",
        mobs: &[],
        npcs: &["Spiruna", "Lisa", " Corporal Easy"],
        portals: &["Ellinia", "El Nath"],
        terrain: "Town Safe Zone",
    },
    StaticMap {
        name: "El Nath",
        region: "Ossyria",
        mobs: &[],
        npcs: &["Alcaster", "Scadur", "Jeff"],
        portals: &["Orbis", "Forest of Dead Trees I"],
        terrain: "Town Safe Zone",
    },
    StaticMap {
        name: "Forest of Dead Trees I",
        region: "El Nath",
        mobs: &["Coolie Zombie"],
        npcs: &[],
        portals: &["El Nath"],
        terrain: "Flat Melee",
    },
];

const STATIC_QUESTS: &[StaticQuest] = &[
    StaticQuest {
        id: "maya_medicine",
        name: "Maya and the Weird Medicine",
        min_level: 15,
        npc: "Maya",
        region: "Henesys",
        reqs: &[("Squishy Liquid", 50)],
        reward: "Brown Bamboo Hat + 2,200 EXP",
    },
    StaticQuest {
        id: "pia_blue_mush",
        name: "Pia and the Blue Mushroom",
        min_level: 20,
        npc: "Pia",
        region: "Henesys",
        reqs: &[("Green Mushroom Cap", 60)],
        reward: "Scroll for Overall Armor 60% / 10%",
    },
    StaticQuest {
        id: "winston_fossil",
        name: "Fixing Blackbull's House",
        min_level: 20,
        npc: "Blackbull",
        region: "Perion",
        reqs: &[("Tree Branch", 30), ("Firewood", 50)],
        reward: "Steel Shield + 3,000 EXP",
    },
    StaticQuest {
        id: "arwen_glass_shoe",
        name: "Arwen and the Glass Shoes",
        min_level: 22,
        npc: "Arwen the Fairy",
        region: "Ellinia",
        reqs: &[("Stump's Teardrop", 1), ("Fire Boar's Tooth", 50)],
        reward: "Fairy's Wand / 7,000 EXP",
    },
    StaticQuest {
        id: "nella_kerning_1",
        name: "Nella & Kerning Citizens I",
        min_level: 15,
        npc: "Nella",
        region: "Kerning City",
        reqs: &[("Bubbling's Huge Bubble", 50), ("Green Mushroom Cap", 50)],
        reward: "Lemon x50 + Glove DEX 60%",
    },
    StaticQuest {
        id: "nella_kerning_2",
        name: "Nella & Kerning Citizens II",
        min_level: 25,
        npc: "Nella",
        region: "Kerning City",
        reqs: &[("Horny Mushroom Cap", 100), ("Jr. Necki Skin", 50)],
        reward: "Overall DEX/LUK 60% Scroll",
    },
    StaticQuest {
        id: "jane_alchemist",
        name: "Jane and the Wild Boar",
        min_level: 25,
        npc: "Jane",
        region: "Lith Harbor",
        reqs: &[("Wild Boar's Tooth", 100), ("Horny Mushroom Cap", 120)],
        reward: "Weapon ATK 60% Scroll + Discount Potion Shop",
    },
    StaticQuest {
        id: "polluted_ant_tunnel",
        name: "99 Zombie Mushrooms / Charm Quest",
        min_level: 24,
        npc: "The Rememberer",
        region: "Sleepywood",
        reqs: &[("Zombie Mushroom's Charm", 100)],
        reward: "12,000 EXP + Mana Elixir x20",
    },
    StaticQuest {
        id: "evil_eye_stew",
        name: "Strange Dish I (Evil & Curse Eye)",
        min_level: 30,
        npc: "Tangoon",
        region: "Sleepywood",
        reqs: &[("Evil Eye Tail", 50), ("Curse Eye Tail", 50)],
        reward: "Shoes Jump / Speed 60% Scroll",
    },
    StaticQuest {
        id: "rowen_cursed_dolls",
        name: "Rowen the Fairy and the Cursed Dolls",
        min_level: 35,
        npc: "Rowen the Fairy",
        region: "Ellinia",
        reqs: &[("Cursed Doll", 600)],
        reward: "Gloves for ATK 60% / 10% + Fame",
    },
    StaticQuest {
        id: "florina_clang",
        name: "Special Taste of Florina Beach",
        min_level: 38,
        npc: "Riel",
        region: "Florina Beach",
        reqs: &[("Lorang Claw", 100), ("Clang Claw", 100)],
        reward: "28,000 EXP + Sunrise Dew x15",
    },
    StaticQuest {
        id: "icarus_pill",
        name: "Icarus and the Flying Pill",
        min_level: 42,
        npc: "Icarus",
        region: "Kerning City",
        reqs: &[("Tablecloth", 100)],
        reward: "Icarus Cape (Speed / Jump / Avoid)",
    },
    StaticQuest {
        id: "alcaster_cape",
        name: "Alcaster and the Dark Crystal",
        min_level: 55,
        npc: "Alcaster",
        region: "El Nath",
        reqs: &[("Zombie's Lost Tooth", 200)],
        reward: "Unlocks Magic/Summoning Rock NPC Shop",
    },
];

const STATIC_ETCS: &[StaticEtc] = &[
    StaticEtc {
        item_name: "Squishy Liquid",
        dropped_by: "Slime / Bubbling",
        npc_price: 5,
    },
    StaticEtc {
        item_name: "Tree Branch",
        dropped_by: "Stump / Axe Stump",
        npc_price: 3,
    },
    StaticEtc {
        item_name: "Firewood",
        dropped_by: "Axe Stump / Dark Axe Stump",
        npc_price: 12,
    },
    StaticEtc {
        item_name: "Stump's Teardrop",
        dropped_by: "Dark Axe Stump",
        npc_price: 50,
    },
    StaticEtc {
        item_name: "Green Mushroom Cap",
        dropped_by: "Green Mushroom",
        npc_price: 10,
    },
    StaticEtc {
        item_name: "Bubbling's Huge Bubble",
        dropped_by: "Bubbling",
        npc_price: 12,
    },
    StaticEtc {
        item_name: "Horny Mushroom Cap",
        dropped_by: "Horny Mushroom",
        npc_price: 17,
    },
    StaticEtc {
        item_name: "Jr. Necki Skin",
        dropped_by: "Jr. Necki",
        npc_price: 15,
    },
    StaticEtc {
        item_name: "Zombie Mushroom's Charm",
        dropped_by: "Zombie Mushroom",
        npc_price: 20,
    },
    StaticEtc {
        item_name: "Wild Boar's Tooth",
        dropped_by: "Wild Boar",
        npc_price: 22,
    },
    StaticEtc {
        item_name: "Fire Boar's Tooth",
        dropped_by: "Fire Boar",
        npc_price: 30,
    },
    StaticEtc {
        item_name: "Evil Eye Tail",
        dropped_by: "Evil Eye",
        npc_price: 25,
    },
    StaticEtc {
        item_name: "Curse Eye Tail",
        dropped_by: "Curse Eye",
        npc_price: 35,
    },
    StaticEtc {
        item_name: "Tablecloth",
        dropped_by: "Jr. Wraith",
        npc_price: 35,
    },
    StaticEtc {
        item_name: "Cursed Doll",
        dropped_by: "Zombie Lupin",
        npc_price: 40,
    },
    StaticEtc {
        item_name: "Lorang Claw",
        dropped_by: "Lorang",
        npc_price: 42,
    },
    StaticEtc {
        item_name: "Clang Claw",
        dropped_by: "Clang",
        npc_price: 55,
    },
    StaticEtc {
        item_name: "Echopus Tentacle",
        dropped_by: "Echopus",
        npc_price: 52,
    },
    StaticEtc {
        item_name: "Salamander Scale",
        dropped_by: "Aqumander",
        npc_price: 48,
    },
    StaticEtc {
        item_name: "Dusk Tail",
        dropped_by: "Duskmander",
        npc_price: 62,
    },
    StaticEtc {
        item_name: "Big Tablecloth",
        dropped_by: "Wraith",
        npc_price: 55,
    },
    StaticEtc {
        item_name: "Drake Skull",
        dropped_by: "Drake",
        npc_price: 60,
    },
    StaticEtc {
        item_name: "Zombie's Lost Tooth",
        dropped_by: "Coolie Zombie",
        npc_price: 65,
    },
];

/// Classic MapleStory physical accuracy needed for 100% hit rate against `(mob_lv, mob_avoid)`.
pub fn calc_accuracy_for_100_hit(player_lv: u8, mob_lv: u8, mob_avoid: u32) -> u32 {
    if mob_avoid == 0 {
        return 1;
    }
    let lv_diff = mob_lv.saturating_sub(player_lv) as f64;
    (((55.0 + 2.0 * lv_diff) * (mob_avoid as f64)) / 15.0)
        .ceil()
        .max(1.0) as u32
}

/// Classic MapleStory physical hit rate percentage (`0.0..=100.0`).
pub fn calc_hit_rate_pct(player_lv: u8, player_acc: u32, mob_lv: u8, mob_avoid: u32) -> f64 {
    if mob_avoid == 0 {
        return 100.0;
    }
    let lv_diff = mob_lv.saturating_sub(player_lv) as f64;
    let acc_100 = ((55.0 + 2.0 * lv_diff) * (mob_avoid as f64)) / 15.0;
    let acc_0 = acc_100 * 0.5;
    if player_acc as f64 >= acc_100 {
        100.0
    } else if (player_acc as f64) <= acc_0 {
        0.0
    } else {
        (((player_acc as f64 - acc_0) / (acc_100 - acc_0)) * 100.0).clamp(0.0, 100.0)
    }
}

/// Computes the shortest Classic World portal route between two map names via BFS.
pub fn find_portal_route(from_map: &str, to_map: &str) -> Vec<String> {
    let from_clean = from_map.split('/').next().unwrap_or(from_map).trim();
    if from_clean.is_empty()
        || to_map.is_empty()
        || from_clean == "Detecting map..."
        || from_clean == "Unknown Map"
    {
        return Vec::new();
    }
    if from_clean.eq_ignore_ascii_case(to_map) {
        return vec![to_map.to_string()];
    }

    let mut adj: HashMap<&str, Vec<&str>> = HashMap::new();
    let mut canonical: HashMap<String, &str> = HashMap::new();
    for m in STATIC_MAPS {
        canonical.insert(m.name.to_ascii_lowercase(), m.name);
        for &p in m.portals {
            adj.entry(m.name).or_default().push(p);
            adj.entry(p).or_default().push(m.name);
        }
    }

    let Some(&start) = canonical.get(&from_clean.to_ascii_lowercase()) else {
        return Vec::new();
    };
    let Some(&goal) = canonical.get(&to_map.to_ascii_lowercase()) else {
        return Vec::new();
    };

    let mut queue = VecDeque::new();
    let mut prev: HashMap<&str, &str> = HashMap::new();
    let mut visited: HashSet<&str> = HashSet::new();
    visited.insert(start);
    queue.push_back(start);

    while let Some(curr) = queue.pop_front() {
        if curr == goal {
            let mut path = vec![goal.to_string()];
            let mut walk = goal;
            while let Some(&p) = prev.get(walk) {
                path.push(p.to_string());
                if p == start {
                    break;
                }
                walk = p;
            }
            path.reverse();
            return path;
        }
        if let Some(neighbors) = adj.get(curr) {
            for &nxt in neighbors {
                if visited.insert(nxt) {
                    prev.insert(nxt, curr);
                    queue.push_back(nxt);
                }
            }
        }
    }
    Vec::new()
}

/// Searches Classic World monsters, maps, quests, and personalized `"For You"` spots in `<1 ms`.
pub fn query_map_buddy(
    query: &str,
    player_lv: u8,
    class_name: &str,
    current_map: &str,
    completed_quest_ids: &[String],
) -> MapBuddyResponse {
    let q = query.trim().to_ascii_lowercase();
    let done: HashSet<&str> = completed_quest_ids.iter().map(|s| s.as_str()).collect();
    let cls = class_name.to_ascii_lowercase();
    let is_cleric = cls.contains("cleric") || cls.contains("priest");
    let is_fp = cls.contains("f/p");
    let is_il = cls.contains("i/l");
    let is_mage = is_cleric || is_fp || is_il || cls.contains("wizard") || cls.contains("mage");
    let is_melee = cls.contains("fighter")
        || cls.contains("page")
        || cls.contains("spearman")
        || cls.contains("warrior")
        || cls.contains("bandit");

    let mut mob_spawns: HashMap<&str, Vec<String>> = HashMap::new();
    for m in STATIC_MAPS {
        for &mob_name in m.mobs {
            mob_spawns
                .entry(mob_name)
                .or_default()
                .push(m.name.to_string());
        }
    }

    let monsters: Vec<MonsterInfo> = STATIC_MOBS
        .iter()
        .filter(|m| {
            q.is_empty()
                || m.name.to_ascii_lowercase().contains(&q)
                || m.drops.iter().any(|d| d.to_ascii_lowercase().contains(&q))
                || mob_spawns
                    .get(m.name)
                    .map(|sp| sp.iter().any(|s| s.to_ascii_lowercase().contains(&q)))
                    .unwrap_or(false)
        })
        .map(|m| MonsterInfo {
            name: m.name.to_string(),
            level: m.level,
            hp: m.hp,
            exp: m.exp,
            avoid: m.avoid,
            undead: m.undead,
            weak_elements: m.weak.iter().map(|s| (*s).to_string()).collect(),
            drops: m.drops.iter().map(|s| (*s).to_string()).collect(),
            spawn_maps: mob_spawns.get(m.name).cloned().unwrap_or_default(),
            acc_for_100_hit: if is_mage {
                0
            } else {
                calc_accuracy_for_100_hit(player_lv.max(1), m.level, m.avoid)
            },
        })
        .collect();

    let maps: Vec<MapInfo> = STATIC_MAPS
        .iter()
        .filter(|m| {
            q.is_empty()
                || m.name.to_ascii_lowercase().contains(&q)
                || m.region.to_ascii_lowercase().contains(&q)
                || m.mobs.iter().any(|mb| mb.to_ascii_lowercase().contains(&q))
                || m.npcs.iter().any(|np| np.to_ascii_lowercase().contains(&q))
        })
        .map(|m| MapInfo {
            name: m.name.to_string(),
            region: m.region.to_string(),
            monsters: m.mobs.iter().map(|s| (*s).to_string()).collect(),
            npcs: m.npcs.iter().map(|s| (*s).to_string()).collect(),
            portals: m.portals.iter().map(|s| (*s).to_string()).collect(),
            terrain: m.terrain.to_string(),
            route_from_current: find_portal_route(current_map, m.name),
        })
        .collect();

    let quests: Vec<QuestInfo> = STATIC_QUESTS
        .iter()
        .filter(|qt| {
            q.is_empty()
                || qt.name.to_ascii_lowercase().contains(&q)
                || qt.npc.to_ascii_lowercase().contains(&q)
                || qt.region.to_ascii_lowercase().contains(&q)
                || qt
                    .reqs
                    .iter()
                    .any(|(it, _)| it.to_ascii_lowercase().contains(&q))
        })
        .map(|qt| QuestInfo {
            id: qt.id.to_string(),
            name: qt.name.to_string(),
            min_level: qt.min_level,
            npc: qt.npc.to_string(),
            region: qt.region.to_string(),
            requirements: qt
                .reqs
                .iter()
                .map(|(it, qty)| QuestRequirement {
                    item_name: (*it).to_string(),
                    qty: *qty,
                })
                .collect(),
            reward: qt.reward.to_string(),
            completed: done.contains(qt.id),
        })
        .collect();

    let mob_lookup: HashMap<&str, &StaticMob> = STATIC_MOBS.iter().map(|m| (m.name, m)).collect();
    let eff_lv = player_lv.max(15);
    let mut for_you: Vec<SpotRecommendation> = Vec::new();
    for m in STATIC_MAPS {
        if m.mobs.is_empty() {
            continue;
        }
        let Some(&primary) = m.mobs.last().and_then(|name| mob_lookup.get(name)) else {
            continue;
        };
        let lv_gap = (primary.level as i32) - (eff_lv as i32);
        if !(-12..=8).contains(&lv_gap) {
            continue;
        }
        let mut score = 100 - (lv_gap.abs() * 6);
        let mut reasons = Vec::new();

        if is_cleric && primary.undead {
            score += 45;
            reasons.push("Undead (Cleric Heal AoE)".to_string());
        }
        if is_fp && primary.weak.contains(&"Fire") {
            score += 30;
            reasons.push("Fire-weak (1.5x F/P)".to_string());
        }
        if is_il && (primary.weak.contains(&"Lightning") || primary.weak.contains(&"Ice")) {
            score += 30;
            reasons.push("Ice/Lightning-weak (1.5x I/L)".to_string());
        }
        if is_melee && m.terrain == "Flat Melee" {
            score += 20;
            reasons.push("Flat melee lanes".to_string());
        } else if !is_melee && m.terrain == "Platforms / Ranged" {
            score += 18;
            reasons.push("Safe ranged perches".to_string());
        }
        if reasons.is_empty() {
            reasons.push(format!("Strong EXP/HP ratio ({} EXP)", primary.exp));
        }

        for_you.push(SpotRecommendation {
            map_name: m.name.to_string(),
            region: m.region.to_string(),
            primary_mob: primary.name.to_string(),
            mob_level: primary.level,
            mob_exp: primary.exp,
            acc_needed: if is_mage {
                0
            } else {
                calc_accuracy_for_100_hit(eff_lv, primary.level, primary.avoid)
            },
            terrain: m.terrain.to_string(),
            reason: reasons.join(" · "),
            score,
            route_from_current: find_portal_route(current_map, m.name),
        });
    }
    for_you.sort_by_key(|a| std::cmp::Reverse(a.score));
    for_you.truncate(8);

    MapBuddyResponse {
        monsters,
        maps,
        quests,
        for_you,
    }
}

/// Evaluates every Classic World ETC item against remaining uncompleted quests so players
/// instantly know what to `KEEP` vs what has `0` future quest demand (`SAFE TO SELL`).
pub fn compute_safe_sell_list(completed_quest_ids: &[String]) -> Vec<SafeSellItem> {
    let done: HashSet<&str> = completed_quest_ids.iter().map(|s| s.as_str()).collect();
    let mut out = Vec::with_capacity(STATIC_ETCS.len());

    for etc in STATIC_ETCS {
        let mut usages = Vec::new();
        let mut total_needed = 0u32;
        let mut remaining_needed = 0u32;
        for qt in STATIC_QUESTS {
            for &(req_item, qty) in qt.reqs {
                if req_item.eq_ignore_ascii_case(etc.item_name) {
                    let is_done = done.contains(qt.id);
                    total_needed += qty;
                    if !is_done {
                        remaining_needed += qty;
                    }
                    usages.push(EtcQuestUsage {
                        quest_id: qt.id.to_string(),
                        quest_name: qt.name.to_string(),
                        min_level: qt.min_level,
                        qty,
                        completed: is_done,
                    });
                }
            }
        }
        out.push(SafeSellItem {
            item_name: etc.item_name.to_string(),
            dropped_by: etc.dropped_by.to_string(),
            npc_price: etc.npc_price,
            total_needed,
            remaining_needed,
            safe_to_sell: remaining_needed == 0,
            usages,
        });
    }
    out
}

/// Matches quest titles or NPC headers read via WinRT OCR from the in-game Quest Window (`Q`)
/// against the Classic World quest catalog, returning matched `quest_id`s.
pub fn match_quests_from_ocr(raw_text: &str) -> Vec<String> {
    let lower = raw_text.to_ascii_lowercase();
    let mut matched = Vec::new();
    for qt in STATIC_QUESTS {
        let q_name = qt.name.to_ascii_lowercase();
        let npc_name = qt.npc.to_ascii_lowercase();
        let sig_words: Vec<&str> = q_name
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|w| w.len() >= 5 && *w != "quest" && *w != "secret")
            .collect();
        let name_hit = lower.contains(&q_name)
            || (sig_words.len() >= 2 && sig_words.iter().take(2).all(|w| lower.contains(w)))
            || (sig_words.len() == 1 && lower.contains(sig_words[0]) && lower.contains(&npc_name));
        if name_hit {
            matched.push(qt.id.to_string());
        }
    }
    matched
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bfs_portal_pathfinder_and_safe_to_sell_lookahead_work() {
        let route = find_portal_route("Henesys", "Ant Tunnel II");
        assert_eq!(
            route,
            vec![
                "Henesys",
                "Dungeon Entrance",
                "Sleepywood",
                "Ant Tunnel I",
                "Ant Tunnel II"
            ]
        );

        let initial = compute_safe_sell_list(&[]);
        let teardrop = initial
            .iter()
            .find(|i| i.item_name == "Stump's Teardrop")
            .unwrap();
        assert_eq!(teardrop.remaining_needed, 1);
        assert!(!teardrop.safe_to_sell);

        // Echopus Tentacle has 0 future quests -> immediately safe to sell
        let tentacle = initial
            .iter()
            .find(|i| i.item_name == "Echopus Tentacle")
            .unwrap();
        assert!(tentacle.safe_to_sell);

        // Complete Arwen's Glass Shoes -> Stump's Teardrop becomes safe to sell!
        let after = compute_safe_sell_list(&["arwen_glass_shoe".to_string()]);
        let teardrop_after = after
            .iter()
            .find(|i| i.item_name == "Stump's Teardrop")
            .unwrap();
        assert_eq!(teardrop_after.remaining_needed, 0);
        assert!(teardrop_after.safe_to_sell);
    }

    #[test]
    fn cleric_recommendations_prioritize_undead_and_accuracy_formula_scales() {
        let res = query_map_buddy("", 46, "Cleric", "Kerning City", &[]);
        assert!(!res.for_you.is_empty());
        // Lv 46 Cleric top recommendation should highlight Wraith (Undead)
        assert_eq!(res.for_you[0].primary_mob, "Wraith");
        assert_eq!(res.for_you[0].acc_needed, 0);

        let warrior_acc = calc_accuracy_for_100_hit(45, 48, 20);
        assert!(warrior_acc >= 80);
        assert_eq!(calc_hit_rate_pct(45, warrior_acc, 48, 20), 100.0);
    }

    #[test]
    fn quest_ocr_matcher_identifies_active_quest_titles() {
        let ids = match_quests_from_ocr(
            "QUEST LOG\nIn Progress:\nIcarus and the Flying Pill\nJane and the Wild Boar",
        );
        assert!(ids.contains(&"icarus_pill".to_string()));
        assert!(ids.contains(&"jane_alchemist".to_string()));
    }
}
