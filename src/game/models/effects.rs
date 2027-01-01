use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum AbilityKind {
    Passive,
    Active,
    Ultimate,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AbilityDefinition {
    pub id: String,
    pub name: String,
    pub kind: AbilityKind,
    pub cooldown_ms: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AbilityState {
    pub ability_id: String,
    pub remaining_cooldown_ms: u32,
    pub charge: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EffectDefinition {
    pub id: String,
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatModifier {
    pub stat: String,
    pub additive: f32,
    pub multiplier: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StatusEffect {
    Burning,
    Slowed,
    Invulnerable,
    Stunned,
    Bleeding,
    Modified(StatModifier),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveEffect {
    pub effect_id: String,
    pub status: StatusEffect,
    pub remaining_ms: Option<u32>,
    pub stacks: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowerupDefinition {
    pub effect: EffectDefinition,
    pub duration_s: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpgradeDefinition {
    pub effect: EffectDefinition,
    pub price: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MutationDefinition {
    pub effect: EffectDefinition,
    pub category: String,
}
