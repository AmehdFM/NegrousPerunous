use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterDefinition {
    pub id: String,
    pub name: String,
    pub health: u32,
    pub abilities: [String; 3],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterState {
    pub character_id: String,
    pub health: Health,
    pub armor: Armor,
    pub inventory: Inventory,
    pub downed_ms: Option<u32>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Health {
    pub current: u32,
    pub maximum: u32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Armor(pub u32);

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Damage {
    pub amount: u32,
    pub critical: bool,
    pub penetration: u8,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Price {
    Starting,
    Cash(u32),
    Roulette,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum FireMode {
    Single,
    Automatic,
    Burst(u8),
    Melee,
    Continuous,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum ProjectileDefinition {
    Hitscan,
    Grenade { speed: f32, radius: f32 },
    Contact,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeaponDefinition {
    pub id: String,
    pub name: String,
    pub category: String,
    pub damage: u32,
    pub pellets: u8,
    pub magazine: u16,
    pub rpm: u16,
    pub reload_ms: u16,
    pub price: Price,
    pub fire_mode: FireMode,
    pub projectile: ProjectileDefinition,
    pub spread_degrees: f32,
    pub range: f32,
    pub penetration: u8,
    pub mobility: f32,
    pub recoil: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeaponRarity {
    pub id: String,
    pub name: String,
    pub weight: u16,
    pub modifiers: u8,
    pub exclusive: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeaponModifier {
    pub effect_id: String,
    pub magnitude: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeaponInstance {
    pub weapon_id: String,
    pub rarity_id: String,
    pub magazine: u16,
    pub reserve: u16,
    pub level: u8,
    pub modifiers: Vec<WeaponModifier>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Inventory {
    pub firearms: Vec<WeaponInstance>,
    pub melee: Option<WeaponInstance>,
    pub items: std::collections::BTreeMap<String, u16>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemDefinition {
    pub id: String,
    pub name: String,
    pub category: String,
    pub description: String,
}
