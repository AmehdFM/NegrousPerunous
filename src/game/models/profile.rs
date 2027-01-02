use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerSettings {
    pub music_volume: u8,
    pub effects_volume: u8,
    pub aim_assist: bool,
    pub reduced_effects: bool,
    pub target_fps: u16,
    pub damage_numbers: bool,
    pub graphics_quality: u8,
    pub show_fps: bool,
    pub joystick_size: u8,
    pub sensitivity: u8,
    pub joystick_position: u8,
    pub dynamic_joysticks: bool,
}

impl Default for PlayerSettings {
    fn default() -> Self {
        Self {
            music_volume: 60,
            effects_volume: 80,
            aim_assist: true,
            reduced_effects: false,
            target_fps: 60,
            damage_numbers: true,
            graphics_quality: 2,
            show_fps: false,
            joystick_size: 100,
            sensitivity: 100,
            joystick_position: 1,
            dynamic_joysticks: true,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlayerStatistics {
    pub matches: u32,
    pub victories: u32,
    pub kills: u32,
    pub revives: u32,
    pub highest_wave: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CharacterProgress {
    pub experience: u64,
    pub skills: BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillNode {
    pub id: String,
    pub required_level: u32,
    pub prerequisite: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillTree {
    pub character_id: String,
    pub nodes: Vec<SkillNode>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WeaponMastery {
    pub experience: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Achievement(pub String);

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Unlock(pub String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerProfile {
    pub name: String,
    pub level: u32,
    pub experience: u64,
    pub settings: PlayerSettings,
    pub statistics: PlayerStatistics,
    pub characters: BTreeMap<String, CharacterProgress>,
    pub weapons: BTreeMap<String, WeaponMastery>,
    pub achievements: BTreeSet<Achievement>,
    pub unlocks: BTreeSet<Unlock>,
}

impl PlayerProfile {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into().trim().to_owned(),
            level: 1,
            experience: 0,
            settings: PlayerSettings::default(),
            statistics: PlayerStatistics::default(),
            characters: BTreeMap::new(),
            weapons: BTreeMap::new(),
            achievements: BTreeSet::new(),
            unlocks: BTreeSet::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchResult {
    pub id: String,
    pub character_id: String,
    pub weapon_id: String,
    pub wave: u32,
    pub kills: u32,
    pub revives: u32,
    pub victory: bool,
}

pub trait ProfileRepository {
    type Error;
    fn load(&self) -> Result<Option<PlayerProfile>, Self::Error>;
    fn save(&mut self, profile: &PlayerProfile) -> Result<(), Self::Error>;
    fn record_result(&mut self, result: &MatchResult) -> Result<bool, Self::Error>;
    fn history(&self) -> Result<Vec<MatchResult>, Self::Error>;
    fn unlock_skill(&mut self, tree: &SkillTree, skill: &str) -> Result<bool, Self::Error>;
}
