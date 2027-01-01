use super::Health;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnemyDefinition {
    pub id: String,
    pub name: String,
    pub health: u32,
    pub damage: u32,
    pub speed: f32,
    pub debut: u8,
    pub behavior: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnemyState {
    pub enemy_id: String,
    pub health: Health,
    pub position: [f32; 2],
    pub target: Option<u64>,
    pub attack_cooldown_ms: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BossDefinition {
    pub id: String,
    pub name: String,
    pub health: u32,
    pub phases: u8,
    pub behavior: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaveDefinition {
    pub number: u8,
    pub count: u16,
    pub boss: Option<String>,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpawnGroup {
    pub enemy_id: String,
    pub count: u16,
    pub interval_ms: u32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Difficulty {
    pub health_multiplier: f32,
    pub damage_multiplier: f32,
    pub count_multiplier: f32,
    pub income_multiplier: f32,
    pub break_seconds: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapDefinition {
    pub id: String,
    pub name: String,
    pub description: String,
    pub interactables: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WorldSector {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConstructionDefinition {
    pub id: String,
    pub name: String,
    pub description: String,
    pub scrap_cost: u32,
    pub health: u32,
    pub needs_power: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InteractableDefinition {
    pub id: String,
    pub name: String,
    pub description: String,
    pub needs_power: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameModeDefinition {
    pub id: String,
    pub name: String,
    pub map_ids: Vec<String>,
    pub opening_waves: u8,
    pub max_players: u8,
}
