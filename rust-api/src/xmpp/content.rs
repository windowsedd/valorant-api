//! Port of `src/xmpp/content/{maps,queues,ranks,content}.ts` — static reference tables.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapObject {
    pub name: &'static str,
    pub uuid: &'static str,
    pub url: &'static str,
}

pub struct Maps;

impl Maps {
    pub const ASCENT: MapObject = MapObject {
        name: "Ascent",
        uuid: "7eaecc1b-4337-bbf6-6ab9-04b8f06b3319",
        url: "/Game/Maps/Ascent/Ascent",
    };
    pub const BIND: MapObject = MapObject {
        name: "Bind",
        uuid: "2c9d57ec-4431-9c5e-2939-8f9ef6dd5cba",
        url: "/Game/Maps/Duality/Duality",
    };
    pub const BREEZE: MapObject = MapObject {
        name: "Breeze",
        uuid: "2fb9a4fd-47b8-4e7d-a969-74b4046ebd53",
        url: "/Game/Maps/Foxtrot/Foxtrot",
    };
    pub const FRACTURE: MapObject = MapObject {
        name: "Fracture",
        uuid: "b529448b-4d60-346e-e89e-00a4c527a405",
        url: "/Game/Maps/Canyon/Canyon",
    };
    pub const HAVEN: MapObject = MapObject {
        name: "Haven",
        uuid: "2bee0dc9-4ffe-519b-1cbd-7fbe763a6047",
        url: "/Game/Maps/Triad/Triad",
    };
    pub const ICEBOX: MapObject = MapObject {
        name: "Icebox",
        uuid: "e2ad5c54-4114-a870-9641-8ea21279579a",
        url: "/Game/Maps/Port/Port",
    };
    pub const SPLIT: MapObject = MapObject {
        name: "Split",
        uuid: "d960549e-485c-e861-8d71-aa9d1aed12a2",
        url: "/Game/Maps/Bonsai/Bonsai",
    };
    pub const THE_RANGE: MapObject = MapObject {
        name: "The Range",
        uuid: "ee613ee9-28b7-4beb-9666-08db13bb2244",
        url: "/Game/Maps/Poveglia/Range",
    };

    pub const ALL: &'static [MapObject] = &[
        Self::ASCENT,
        Self::BIND,
        Self::BREEZE,
        Self::FRACTURE,
        Self::HAVEN,
        Self::ICEBOX,
        Self::SPLIT,
        Self::THE_RANGE,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueueObject {
    pub id: &'static str,
    pub name: &'static str,
}

pub struct Queues;

impl Queues {
    pub const COMPETITIVE: QueueObject = QueueObject {
        id: "competitive",
        name: "Competitive",
    };
    pub const CUSTOM: QueueObject = QueueObject {
        id: "custom",
        name: "Custom",
    };
    pub const DEATHMATCH: QueueObject = QueueObject {
        id: "deathmatch",
        name: "Deathmatch",
    };
    pub const ESCALATION: QueueObject = QueueObject {
        id: "ggteam",
        name: "Escalation",
    };
    pub const NEW_MAP: QueueObject = QueueObject {
        id: "newmap",
        name: "New Map",
    };
    pub const REPLICATION: QueueObject = QueueObject {
        id: "onefa",
        name: "Replication",
    };
    pub const SNOWBALL_FIGHT: QueueObject = QueueObject {
        id: "snowball",
        name: "Snowball Fight",
    };
    pub const SPIKE_RUSH: QueueObject = QueueObject {
        id: "spikerush",
        name: "Spike Rush",
    };
    pub const UNRATED: QueueObject = QueueObject {
        id: "unrated",
        name: "Unrated",
    };

    pub const ALL: &'static [QueueObject] = &[
        Self::COMPETITIVE,
        Self::CUSTOM,
        Self::DEATHMATCH,
        Self::ESCALATION,
        Self::NEW_MAP,
        Self::REPLICATION,
        Self::SNOWBALL_FIGHT,
        Self::SPIKE_RUSH,
        Self::UNRATED,
    ];
}

/// Port of the `Ranks` TS enum (auto-numbered from 0, so `Iron1 == 3`).
/// Source: https://github.com/giorgi-o/CrossPlatformPlaying/blob/1052dae/CrossPlatformPlaying.plugin.js#L1796
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum Ranks {
    Unranked = 0,
    Unused1 = 1,
    Unused2 = 2,
    Iron1 = 3,
    Iron2 = 4,
    Iron3 = 5,
    Bronze1 = 6,
    Bronze2 = 7,
    Bronze3 = 8,
    Silver1 = 9,
    Silver2 = 10,
    Silver3 = 11,
    Gold1 = 12,
    Gold2 = 13,
    Gold3 = 14,
    Platinum1 = 15,
    Platinum2 = 16,
    Platinum3 = 17,
    Diamond1 = 18,
    Diamond2 = 19,
    Diamond3 = 20,
    Ascendant1 = 21,
    Ascendant2 = 22,
    Ascendant3 = 23,
    Immortal1 = 24,
    Immortal2 = 25,
    Immortal3 = 26,
    Radiant = 27,
}
