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
    #[serde(default)]
    pub closest_route: Vec<String>,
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
    #[serde(default)]
    pub in_progress: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuestScanReport {
    pub mode: String,
    pub detected_tab: String,
    pub matched_ids: Vec<String>,
    pub matched_names: Vec<String>,
    pub newly_added_count: usize,
    pub total_completed: usize,
    pub total_in_progress: usize,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpotRecommendation {
    pub map_name: String,
    pub region: String,
    pub primary_mob: String,
    pub mob_level: u8,
    #[serde(default)]
    pub mob_hp: u32,
    pub mob_exp: u32,
    #[serde(default)]
    pub mob_avoid: u32,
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
    #[serde(default)]
    pub safe_sell: Vec<SafeSellItem>,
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
        id: "roger_apple",
        name: "Roger's Apple",
        min_level: 1,
        npc: "Roger",
        region: "Maple Island",
        reqs: &[],
        reward: "Red Potion x3 + Apple x3 + 10 EXP",
    },
    StaticQuest {
        id: "mai_training",
        name: "Mai's First Training",
        min_level: 3,
        npc: "Mai",
        region: "Maple Island",
        reqs: &[("Snail Shell", 5)],
        reward: "150 EXP + Razor / Beginner Weapon",
    },
    StaticQuest {
        id: "pio_recycling",
        name: "Pio and the Recycling",
        min_level: 6,
        npc: "Pio",
        region: "Maple Island",
        reqs: &[("Tree Branch", 10), ("Squishy Liquid", 5)],
        reward: "Relaxer Chair + 250 EXP",
    },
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
        id: "ming_worry_1",
        name: "Mrs. Ming Ming's First Worry",
        min_level: 15,
        npc: "Mrs. Ming Ming",
        region: "Henesys",
        reqs: &[
            ("Slime Bubble", 20),
            ("Bubbling's Huge Bubble", 50),
            ("Pig's Ribbon", 100),
        ],
        reward: "3,500 EXP + Fame",
    },
    StaticQuest {
        id: "ming_worry_2",
        name: "Mrs. Ming Ming's Second Worry",
        min_level: 21,
        npc: "Mrs. Ming Ming",
        region: "Henesys",
        reqs: &[("Pig's Head", 10), ("Octopus Leg", 30)],
        reward: "Ribbon Pig Headband + 6,000 EXP",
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
        id: "john_flower_1",
        name: "John's Pink Flower Basket",
        min_level: 15,
        npc: "John",
        region: "Lith Harbor",
        reqs: &[],
        reward: "Screw x30 (Sleepywood B1 Jump Quest)",
    },
    StaticQuest {
        id: "pia_blue_mush",
        name: "Pia and the Blue Mushroom",
        min_level: 20,
        npc: "Pia",
        region: "Henesys",
        reqs: &[("Blue Mushroom Cap", 60), ("Green Mushroom Cap", 60)],
        reward: "Scroll for Overall Armor 60% / 10%",
    },
    StaticQuest {
        id: "chief_stan_alex",
        name: "Alex the Runaway Kid",
        min_level: 20,
        npc: "Alex",
        region: "Kerning City",
        reqs: &[("Pig's Ribbon", 100), ("Evil Eye Tail", 50)],
        reward: "Gold / Emerald Earrings + Fame",
    },
    StaticQuest {
        id: "shumi_coin",
        name: "Shumi's Lost Coin",
        min_level: 20,
        npc: "Shumi",
        region: "Kerning City",
        reqs: &[],
        reward: "Random Ore x10 + Fame (Subway B1 Jump Quest)",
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
        id: "betty_fossil",
        name: "Dr. Betty's Research on Fossils",
        min_level: 22,
        npc: "Dr. Betty",
        region: "Ellinia",
        reqs: &[("Leaf", 50), ("Tree Branch", 40)],
        reward: "Overall Armor Scroll + 5,500 EXP",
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
        id: "camila_gem",
        name: "Camila's Gem",
        min_level: 23,
        npc: "Camila",
        region: "Henesys",
        reqs: &[],
        reward: "Piece of Cake x30 + 5,400 EXP + 2 Fame",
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
        id: "shawn_excavator",
        name: "Shawn the Excavator's Request",
        min_level: 25,
        npc: "Shawn",
        region: "Perion",
        reqs: &[("Wooden Mask", 50), ("Rocky Mask", 50)],
        reward: "Scroll for Helmet DEF 60% / 10%",
    },
    StaticQuest {
        id: "sabitrama_diet",
        name: "Sabitrama and the Diet Medicine",
        min_level: 25,
        npc: "Sabitrama",
        region: "Sleepywood",
        reqs: &[],
        reward: "Overall Armor for DEX 60% / 10% (Forest of Patience)",
    },
    StaticQuest {
        id: "esther_shield",
        name: "A Clue to the Secret Book",
        min_level: 25,
        npc: "Ronnie",
        region: "Ellinia",
        reqs: &[("Lupin's Banana", 50)],
        reward: "Unagi x30 + Sauna Chain Step",
    },
    StaticQuest {
        id: "john_flower_2",
        name: "John's Present",
        min_level: 30,
        npc: "John",
        region: "Lith Harbor",
        reqs: &[],
        reward: "Blue / Red Flower Earrings (B2 Jump Quest)",
    },
    StaticQuest {
        id: "shumi_bundle",
        name: "Shumi's Lost Bundle of Money",
        min_level: 30,
        npc: "Shumi",
        region: "Kerning City",
        reqs: &[],
        reward: "Elixir x15 + Shoes Speed 60% (Subway B2)",
    },
    StaticQuest {
        id: "luke_security",
        name: "Luke the Security Guy",
        min_level: 30,
        npc: "Luke",
        region: "Sleepywood",
        reqs: &[("Jr. Necki Skin", 100), ("Stirge Wing", 50)],
        reward: "Scroll for Cape Magic/Weapon DEF 60%",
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
        id: "wetbottom_sauna",
        name: "Mr. Wetbottom's Secret Book",
        min_level: 30,
        npc: "Mr. Wetbottom",
        region: "Sleepywood",
        reqs: &[
            ("Lupin's Banana", 50),
            ("Curse Eye Tail", 50),
            ("Pig's Head", 5),
        ],
        reward: "Sauna Robe (10 Slot Overall)",
    },
    StaticQuest {
        id: "lisa_medicine",
        name: "Lisa's Special Medicine",
        min_level: 30,
        npc: "Lisa",
        region: "Orbis",
        reqs: &[("Fierry's Tentacle", 1)],
        reward: "Elixir x20 + 9,200 EXP",
    },
    StaticQuest {
        id: "icarus_balloon",
        name: "Icarus and the Balloon",
        min_level: 32,
        npc: "Icarus",
        region: "Kerning City",
        reqs: &[("Tablecloth", 100), ("Alligator Skin Pouch", 10)],
        reward: "13,000 EXP + Unlocks Flying Pill",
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
        id: "kriel_helping",
        name: "Helping Kriel Out",
        min_level: 35,
        npc: "Kriel the Fairy",
        region: "Orbis",
        reqs: &[("Solid Horn", 200), ("Nependeath Seed", 50)],
        reward: "Cape Stat Scroll 60% + 18,000 EXP",
    },
    StaticQuest {
        id: "florina_clang",
        name: "Special Taste of Florina Beach",
        min_level: 38,
        npc: "Riel",
        region: "Florina Beach",
        reqs: &[
            ("Lorang Claw", 100),
            ("Clang Claw", 100),
            ("Tortie Shell", 50),
        ],
        reward: "28,000 EXP + Sunrise Dew x15",
    },
    StaticQuest {
        id: "corporal_easy_pixie",
        name: "Collecting Pixie Pieces",
        min_level: 38,
        npc: "Corporal Easy",
        region: "Orbis",
        reqs: &[
            ("Star Pixie's StarPiece", 100),
            ("Lunar Pixie's MoonPiece", 80),
        ],
        reward: "Shoes for Jump / DEX 60% + 22,000 EXP",
    },
    StaticQuest {
        id: "shumi_sack",
        name: "Shumi's Lost Sack of Money",
        min_level: 40,
        npc: "Shumi",
        region: "Kerning City",
        reqs: &[],
        reward: "Random 10% Weapon Scroll + Fame (Subway B3)",
    },
    StaticQuest {
        id: "jane_alchemist_2",
        name: "Jane's Second Experiment",
        min_level: 40,
        npc: "Jane",
        region: "Lith Harbor",
        reqs: &[("Malady's Experimental Frog", 20), ("Drake's Blood", 3)],
        reward: "Gloves ATK 60% / Weapon Scroll + Cheap Potions",
    },
    StaticQuest {
        id: "icarus_pill",
        name: "Icarus and the Flying Pill",
        min_level: 42,
        npc: "Icarus",
        region: "Kerning City",
        reqs: &[
            ("Tablecloth", 50),
            ("Witch Grass Leaf", 20),
            ("Medicine With Weird Vibes", 50),
        ],
        reward: "Icarus Cape (Speed / Jump / Avoid)",
    },
    StaticQuest {
        id: "manji_gladius",
        name: "Manji and the Old Gladius",
        min_level: 45,
        npc: "Manji",
        region: "Perion",
        reqs: &[
            ("Piece of Ice", 1),
            ("Ancient Scroll", 1),
            ("Flaming Feather", 1),
        ],
        reward: "Hero's Gladius + 30,000 EXP",
    },
    StaticQuest {
        id: "chrishrama_drake",
        name: "Chrishrama and the Drake Skulls",
        min_level: 45,
        npc: "Chrishrama",
        region: "Sleepywood",
        reqs: &[("Drake Skull", 50)],
        reward: "Scroll for Shield / Cape 60% + 26,000 EXP",
    },
    StaticQuest {
        id: "sabitrama_anti_aging",
        name: "Sabitrama's Anti-Aging Medicine",
        min_level: 50,
        npc: "Sabitrama",
        region: "Sleepywood",
        reqs: &[],
        reward: "Overall Armor Scroll 10% / 60% (Deep Patience)",
    },
    StaticQuest {
        id: "spiruna_crystal",
        name: "Spiruna's Black Crystal",
        min_level: 55,
        npc: "Spiruna",
        region: "Orbis",
        reqs: &[("Cracked Black Crystal", 1)],
        reward: "35,000 EXP + Book of Ancient Chain",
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
    StaticQuest {
        id: "john_flower_3",
        name: "John's Last Present",
        min_level: 60,
        npc: "John",
        region: "Lith Harbor",
        reqs: &[],
        reward: "Pink-Flowered Earrings + Gloves ATK Scroll",
    },
    StaticQuest {
        id: "scadur_fur_coat",
        name: "Scadur's New Fur Coat",
        min_level: 60,
        npc: "Scadur",
        region: "El Nath",
        reqs: &[
            ("Hector's Tail", 300),
            ("White Pang's Tail", 300),
            ("Yeti's Horn", 100),
        ],
        reward: "65,000 EXP + Cape Warmness Scroll",
    },
];

const STATIC_ETCS: &[StaticEtc] = &[
    StaticEtc {
        item_name: "Snail Shell",
        dropped_by: "Snail",
        npc_price: 2,
    },
    StaticEtc {
        item_name: "Red Snail Shell",
        dropped_by: "Red Snail",
        npc_price: 8,
    },
    StaticEtc {
        item_name: "Slime Bubble",
        dropped_by: "Slime",
        npc_price: 50,
    },
    StaticEtc {
        item_name: "Squishy Liquid",
        dropped_by: "Slime / Bubbling",
        npc_price: 5,
    },
    StaticEtc {
        item_name: "Pig's Ribbon",
        dropped_by: "Ribbon Pig",
        npc_price: 7,
    },
    StaticEtc {
        item_name: "Pig's Head",
        dropped_by: "Pig / Ribbon Pig",
        npc_price: 70,
    },
    StaticEtc {
        item_name: "Octopus Leg",
        dropped_by: "Octopus",
        npc_price: 12,
    },
    StaticEtc {
        item_name: "Leaf",
        dropped_by: "Dark Stump",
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
        item_name: "Blue Mushroom Cap",
        dropped_by: "Blue Mushroom",
        npc_price: 12,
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
        item_name: "Wooden Mask",
        dropped_by: "Wooden Mask",
        npc_price: 16,
    },
    StaticEtc {
        item_name: "Rocky Mask",
        dropped_by: "Rocky Mask",
        npc_price: 18,
    },
    StaticEtc {
        item_name: "Jr. Necki Skin",
        dropped_by: "Jr. Necki",
        npc_price: 15,
    },
    StaticEtc {
        item_name: "Stirge Wing",
        dropped_by: "Stirge",
        npc_price: 18,
    },
    StaticEtc {
        item_name: "Lupin's Banana",
        dropped_by: "Lupin",
        npc_price: 25,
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
        item_name: "Alligator Skin Pouch",
        dropped_by: "Ligator",
        npc_price: 30,
    },
    StaticEtc {
        item_name: "Witch Grass Leaf",
        dropped_by: "Witch's Herb (Swamp)",
        npc_price: 1,
    },
    StaticEtc {
        item_name: "Tablecloth",
        dropped_by: "Jr. Wraith",
        npc_price: 35,
    },
    StaticEtc {
        item_name: "Medicine With Weird Vibes",
        dropped_by: "Wraith",
        npc_price: 45,
    },
    StaticEtc {
        item_name: "Big Tablecloth",
        dropped_by: "Wraith",
        npc_price: 55,
    },
    StaticEtc {
        item_name: "Cursed Doll",
        dropped_by: "Zombie Lupin",
        npc_price: 40,
    },
    StaticEtc {
        item_name: "Fierry's Tentacle",
        dropped_by: "Fierry",
        npc_price: 32,
    },
    StaticEtc {
        item_name: "Star Pixie's StarPiece",
        dropped_by: "Star Pixie",
        npc_price: 34,
    },
    StaticEtc {
        item_name: "Lunar Pixie's MoonPiece",
        dropped_by: "Lunar Pixie",
        npc_price: 45,
    },
    StaticEtc {
        item_name: "Solid Horn",
        dropped_by: "Jr. Cellion / Jr. Lioner / Jr. Grupin",
        npc_price: 35,
    },
    StaticEtc {
        item_name: "Lioner Tail",
        dropped_by: "Lioner",
        npc_price: 60,
    },
    StaticEtc {
        item_name: "Nependeath Seed",
        dropped_by: "Nependeath",
        npc_price: 44,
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
        item_name: "Tortie Shell",
        dropped_by: "Tortie",
        npc_price: 40,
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
        item_name: "Malady's Experimental Frog",
        dropped_by: "Malady",
        npc_price: 58,
    },
    StaticEtc {
        item_name: "Drake Skull",
        dropped_by: "Drake",
        npc_price: 60,
    },
    StaticEtc {
        item_name: "Drake's Blood",
        dropped_by: "Drake",
        npc_price: 100,
    },
    StaticEtc {
        item_name: "Piece of Ice",
        dropped_by: "Ice Drake",
        npc_price: 100,
    },
    StaticEtc {
        item_name: "Ancient Scroll",
        dropped_by: "Dark Drake / Golem",
        npc_price: 100,
    },
    StaticEtc {
        item_name: "Flaming Feather",
        dropped_by: "Red Drake",
        npc_price: 100,
    },
    StaticEtc {
        item_name: "Cracked Black Crystal",
        dropped_by: "Cellion / Lioner / Grupin",
        npc_price: 80,
    },
    StaticEtc {
        item_name: "Hector's Tail",
        dropped_by: "Hector",
        npc_price: 58,
    },
    StaticEtc {
        item_name: "White Pang's Tail",
        dropped_by: "White Pang",
        npc_price: 68,
    },
    StaticEtc {
        item_name: "Yeti's Horn",
        dropped_by: "Yeti",
        npc_price: 80,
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

/// Searches Classic World monsters, maps, quests, personalized `"For You"` spots, and Safe-Sell ETCs.
pub fn query_map_buddy(
    query: &str,
    player_lv: u8,
    class_name: &str,
    current_map: &str,
    completed_quest_ids: &[String],
) -> MapBuddyResponse {
    query_map_buddy_with_state(
        query,
        player_lv,
        class_name,
        current_map,
        completed_quest_ids,
        &[],
    )
}

/// Full stateful Map Buddy query including both `completed` and `in_progress` quest IDs plus
/// unified Safe-Sell ETC items filtered by `query`.
pub fn query_map_buddy_with_state(
    query: &str,
    player_lv: u8,
    class_name: &str,
    current_map: &str,
    completed_quest_ids: &[String],
    in_progress_quest_ids: &[String],
) -> MapBuddyResponse {
    let q = query.trim().to_ascii_lowercase();
    let done: HashSet<&str> = completed_quest_ids.iter().map(|s| s.as_str()).collect();
    let active: HashSet<&str> = in_progress_quest_ids.iter().map(|s| s.as_str()).collect();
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
        .map(|m| {
            let spawns = mob_spawns.get(m.name).cloned().unwrap_or_default();
            let closest_route = spawns
                .iter()
                .map(|sp| find_portal_route(current_map, sp))
                .filter(|r| !r.is_empty())
                .min_by_key(|r| r.len())
                .unwrap_or_default();
            MonsterInfo {
                name: m.name.to_string(),
                level: m.level,
                hp: m.hp,
                exp: m.exp,
                avoid: m.avoid,
                undead: m.undead,
                weak_elements: m.weak.iter().map(|s| (*s).to_string()).collect(),
                drops: m.drops.iter().map(|s| (*s).to_string()).collect(),
                spawn_maps: spawns,
                acc_for_100_hit: if is_mage {
                    0
                } else {
                    calc_accuracy_for_100_hit(player_lv.max(1), m.level, m.avoid)
                },
                closest_route,
            }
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
        .map(|qt| {
            let is_done = done.contains(qt.id);
            QuestInfo {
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
                completed: is_done,
                in_progress: !is_done && active.contains(qt.id),
            }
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
            mob_hp: primary.hp,
            mob_exp: primary.exp,
            mob_avoid: primary.avoid,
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

    let safe_sell = compute_safe_sell_list(completed_quest_ids)
        .into_iter()
        .filter(|it| {
            q.is_empty()
                || it.item_name.to_ascii_lowercase().contains(&q)
                || it.dropped_by.to_ascii_lowercase().contains(&q)
                || it
                    .usages
                    .iter()
                    .any(|u| u.quest_name.to_ascii_lowercase().contains(&q))
        })
        .collect();

    MapBuddyResponse {
        monsters,
        maps,
        quests,
        for_you,
        safe_sell,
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

fn is_quest_stopword(w: &str) -> bool {
    matches!(
        w,
        "and"
            | "the"
            | "for"
            | "with"
            | "from"
            | "quest"
            | "secret"
            | "lost"
            | "citizens"
            | "fairy"
            | "mrs"
    )
}

/// Matches quest titles read via WinRT OCR from the in-game Quest Window (`Q`) against the
/// Classic World quest catalog without cross-matching multi-stage sibling quests.
pub fn match_quests_from_ocr(raw_text: &str) -> Vec<String> {
    let lower = raw_text.to_ascii_lowercase();
    let ocr_tokens: HashSet<&str> = lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|t| !t.is_empty())
        .collect();
    let mut matched = Vec::new();

    for qt in STATIC_QUESTS {
        let q_name = qt.name.to_ascii_lowercase();
        if q_name == "john's present"
            && lower.contains("last present")
            && !lower.contains("john's present")
        {
            continue;
        }
        if lower.contains(&q_name) {
            matched.push(qt.id.to_string());
            continue;
        }

        let raw_q_tokens: Vec<&str> = q_name
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect();
        if raw_q_tokens.last() == Some(&"ii") && !ocr_tokens.contains("ii") {
            continue;
        }
        if raw_q_tokens.last() == Some(&"i") && !ocr_tokens.contains("i") {
            continue;
        }

        let mut sig_words: Vec<&str> = Vec::new();
        for w in &raw_q_tokens {
            if w.len() >= 4 && !is_quest_stopword(w) && !sig_words.contains(w) {
                sig_words.push(w);
            }
        }
        let npc_first = qt
            .npc
            .split(|c: char| !c.is_ascii_alphanumeric())
            .find(|w| w.len() >= 3)
            .map(|w| w.to_ascii_lowercase());

        let hit = if sig_words.len() >= 4 {
            sig_words
                .iter()
                .filter(|&&w| ocr_tokens.contains(w))
                .count()
                >= 3
        } else if sig_words.len() >= 2 {
            sig_words.iter().all(|&w| ocr_tokens.contains(w))
        } else if sig_words.len() == 1 {
            ocr_tokens.contains(sig_words[0])
                && npc_first
                    .as_deref()
                    .map(|np| ocr_tokens.contains(np))
                    .unwrap_or(false)
        } else {
            false
        };

        if hit {
            matched.push(qt.id.to_string());
        }
    }
    matched
}

/// Applies a Quest Window (`Q`) OCR scan in `"completed"`, `"in_progress"`, or `"auto"` mode,
/// merging matched quests into `completed_ids` or `in_progress_ids` and returning a summary report.
pub fn apply_quest_ocr_scan(
    raw_text: &str,
    requested_mode: &str,
    completed_ids: &mut Vec<String>,
    in_progress_ids: &mut Vec<String>,
) -> QuestScanReport {
    let lower = raw_text.to_ascii_lowercase();
    let detected_tab = match requested_mode {
        "completed" => "Completed".to_string(),
        "in_progress" => "In Progress".to_string(),
        _ => {
            if lower.contains("completed") && !lower.contains("in progress") {
                "Completed".to_string()
            } else {
                "In Progress".to_string()
            }
        }
    };
    let is_completed_scan = detected_tab == "Completed";
    let matched_ids = match_quests_from_ocr(raw_text);
    let mut matched_names = Vec::new();
    let mut newly_added_count = 0usize;

    for id in &matched_ids {
        if let Some(qt) = STATIC_QUESTS.iter().find(|q| q.id == id) {
            matched_names.push(qt.name.to_string());
        }
        if is_completed_scan {
            if !completed_ids.contains(id) {
                completed_ids.push(id.clone());
                newly_added_count += 1;
            }
            in_progress_ids.retain(|x| x != id);
        } else if !completed_ids.contains(id) && !in_progress_ids.contains(id) {
            in_progress_ids.push(id.clone());
            newly_added_count += 1;
        }
    }

    let message = if matched_ids.is_empty() {
        format!(
            "0 quests matched on {} scan — press Q, keep the Quest list uncovered, and scan again.",
            detected_tab
        )
    } else if is_completed_scan {
        format!(
            "✓ Marked {} quest(s) Completed (+{} new) · {} Completed synced to Safe Sell!",
            matched_ids.len(),
            newly_added_count,
            completed_ids.len()
        )
    } else {
        format!(
            "✓ Matched {} active/available quest(s) (+{} new) · {} In Progress tracked.",
            matched_ids.len(),
            newly_added_count,
            in_progress_ids.len()
        )
    };

    QuestScanReport {
        mode: requested_mode.to_string(),
        detected_tab,
        matched_ids,
        matched_names,
        newly_added_count,
        total_completed: completed_ids.len(),
        total_in_progress: in_progress_ids.len(),
        message,
    }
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
        assert!(res.quests.len() >= 35);
        assert!(!res.safe_sell.is_empty());
        // Lv 46 Cleric top recommendation should highlight Wraith (Undead)
        assert_eq!(res.for_you[0].primary_mob, "Wraith");
        assert_eq!(res.for_you[0].acc_needed, 0);

        let warrior_acc = calc_accuracy_for_100_hit(45, 48, 20);
        assert!(warrior_acc >= 80);
        assert_eq!(calc_hit_rate_pct(45, warrior_acc, 48, 20), 100.0);
    }

    #[test]
    fn quest_ocr_distinguishes_sibling_quests_and_syncs_completed_and_active() {
        let mut completed = Vec::new();
        let mut active = Vec::new();

        // Scan In-Progress tab: Icarus Flying Pill + Mrs. Ming Ming's Second Worry
        let rep_active = apply_quest_ocr_scan(
            "QUEST LOG - In Progress\nIcarus and the Flying Pill\nMrs. Ming Ming's Second Worry",
            "in_progress",
            &mut completed,
            &mut active,
        );
        assert_eq!(rep_active.newly_added_count, 2);
        assert!(active.contains(&"icarus_pill".to_string()));
        assert!(!active.contains(&"icarus_balloon".to_string()));
        assert!(active.contains(&"ming_worry_2".to_string()));
        assert!(!active.contains(&"ming_worry_1".to_string()));

        // Scan Completed tab: completes Icarus Balloon + Icarus Flying Pill -> Tablecloth becomes SAFE TO SELL!
        let rep_done = apply_quest_ocr_scan(
            "QUEST LOG - Completed\nIcarus and the Balloon\nIcarus and the Flying Pill",
            "completed",
            &mut completed,
            &mut active,
        );
        assert_eq!(rep_done.newly_added_count, 2);
        assert!(completed.contains(&"icarus_balloon".to_string()));
        assert!(completed.contains(&"icarus_pill".to_string()));
        assert!(!active.contains(&"icarus_pill".to_string()));

        let safe_after = compute_safe_sell_list(&completed);
        let tablecloth = safe_after
            .iter()
            .find(|i| i.item_name == "Tablecloth")
            .unwrap();
        assert_eq!(tablecloth.remaining_needed, 0);
        assert!(tablecloth.safe_to_sell);
    }
}
