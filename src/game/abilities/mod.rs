use super::{
    catalog::GameCatalog,
    models::{CharacterProgress, CharacterState},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SkillAction {
    InstantReload,
    AreaHeal,
    AutoTurret,
    Dash,
    MarkTargets,
    ChemicalGrenade,
    InfiniteAmmo,
    MassRevive,
    CombatDrone,
    Fury,
    PiercingShots,
    InfectionCloud,
}

impl SkillAction {
    fn from_id(id: &str) -> Option<Self> {
        Some(match id {
            "instant_reload" => Self::InstantReload,
            "area_heal" => Self::AreaHeal,
            "auto_turret" => Self::AutoTurret,
            "dash" => Self::Dash,
            "mark_targets" => Self::MarkTargets,
            "chemical_grenade" => Self::ChemicalGrenade,
            "infinite_ammo" => Self::InfiniteAmmo,
            "mass_revive" => Self::MassRevive,
            "combat_drone" => Self::CombatDrone,
            "fury" => Self::Fury,
            "piercing_shots" => Self::PiercingShots,
            "infection_cloud" => Self::InfectionCloud,
            _ => return None,
        })
    }
    pub fn duration_ms(self) -> u32 {
        match self {
            Self::AutoTurret | Self::Fury => 12000,
            Self::MarkTargets => 8000,
            Self::InfiniteAmmo | Self::PiercingShots => 15000,
            Self::CombatDrone => 20000,
            Self::InfectionCloud => 10000,
            Self::InstantReload
            | Self::AreaHeal
            | Self::Dash
            | Self::ChemicalGrenade
            | Self::MassRevive => 0,
        }
    }
    pub fn affect_ally(self, ally: &mut CharacterState, distance: f32) -> bool {
        if !(0.0..=125.0).contains(&distance) {
            return false;
        }
        let hp = &mut ally.health;
        match self {
            Self::AreaHeal
                if ally.downed_ms.is_none() && hp.current > 0 && hp.current < hp.maximum =>
            {
                hp.current = hp.current.saturating_add(40).min(hp.maximum)
            }
            Self::MassRevive if ally.downed_ms.is_some_and(|ms| ms > 0) => {
                ally.downed_ms = None;
                hp.current = hp.maximum.div_ceil(2);
            }
            _ => return false,
        }
        true
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AbilityKit {
    passive_id: String,
    active: SkillAction,
    ultimate: SkillAction,
    active_ms: u32,
    ultimate_ms: u32,
    cooldown_ms: u32,
    cooldown_length_ms: u32,
    regen_ms: u32,
    charge: u8,
    passive_rank: u32,
    ultimate_rank: u32,
}

impl AbilityKit {
    pub fn new(catalog: &GameCatalog, id: &str) -> Option<Self> {
        Self::with_progress(catalog, id, &CharacterProgress::default())
    }
    pub fn with_progress(
        catalog: &GameCatalog,
        id: &str,
        progress: &CharacterProgress,
    ) -> Option<Self> {
        let character = catalog.characters.iter().find(|c| c.id == id)?;
        let [passive, active, ultimate] = &character.abilities;
        let definition = catalog.abilities.iter().find(|d| d.id == *active)?;
        let rank = |id: &str| -> u32 {
            if progress.skills.contains(&format!("{id}.mastery")) {
                2
            } else if progress.skills.contains(&format!("{id}.training")) {
                1
            } else {
                0
            }
        };
        Some(Self {
            passive_id: passive.clone(),
            active: SkillAction::from_id(active)?,
            ultimate: SkillAction::from_id(ultimate)?,
            active_ms: 0,
            ultimate_ms: 0,
            cooldown_ms: 0,
            cooldown_length_ms: definition
                .cooldown_ms
                .saturating_mul(100 - 10 * rank(active))
                / 100,
            regen_ms: 0,
            charge: 0,
            passive_rank: rank(passive),
            ultimate_rank: rank(ultimate),
        })
    }
    pub fn tick(&mut self, elapsed_ms: u32) -> u32 {
        self.cooldown_ms = self.cooldown_ms.saturating_sub(elapsed_ms);
        self.active_ms = self.active_ms.saturating_sub(elapsed_ms);
        self.ultimate_ms = self.ultimate_ms.saturating_sub(elapsed_ms);
        if self.passive() != "recovery" {
            return 0;
        }
        self.regen_ms = self.regen_ms.saturating_add(elapsed_ms);
        let seconds = self.regen_ms / 1000;
        self.regen_ms %= 1000;
        seconds * (1 + self.passive_rank)
    }
    pub fn advance_cooldown(&mut self, bonus: u32) {
        self.cooldown_ms = self.cooldown_ms.saturating_sub(bonus);
    }
    pub fn cooldown_ms(&self) -> u32 {
        self.cooldown_ms
    }
    pub fn charge(&self) -> u8 {
        self.charge
    }
    pub fn active(&mut self) -> Option<SkillAction> {
        if self.cooldown_ms > 0 || self.active_ms > 0 {
            return None;
        }
        self.cooldown_ms = self.cooldown_length_ms;
        self.active_ms = self.active.duration_ms();
        Some(self.active)
    }
    pub fn add_charge(&mut self, amount: u8) {
        let gain = u32::from(amount) * (100 + self.ultimate_rank * 10) / 100;
        self.charge = (u32::from(self.charge) + gain).min(100) as u8
    }
    pub fn ultimate(&mut self) -> Option<SkillAction> {
        if self.charge < 100 || self.ultimate_ms > 0 {
            return None;
        }
        self.charge = 0;
        self.ultimate_ms = self.ultimate.duration_ms();
        Some(self.ultimate)
    }
    pub fn running(&self, action: SkillAction) -> bool {
        (self.active == action && self.active_ms > 0)
            || (self.ultimate == action && self.ultimate_ms > 0)
    }
    pub fn passive(&self) -> &str {
        &self.passive_id
    }
    pub fn recoil(&self, base: f32) -> f32 {
        if self.passive() == "steady_aim" {
            base * (0.75 - 0.05 * self.passive_rank as f32)
        } else {
            base
        }
    }
    pub fn crit_multiplier(&self) -> f32 {
        if self.passive() == "critical_damage" {
            1.3 + 0.1 * self.passive_rank as f32
        } else {
            1.0
        }
    }
    pub fn repair_cost(&self, base: u32) -> u32 {
        if self.passive() == "cheap_repairs" {
            base - base / 4 - base / 20 * self.passive_rank
        } else {
            base
        }
    }
    pub fn debuff_duration(&self, base: u32) -> u32 {
        if self.passive() == "resistance" {
            base - base / 3 - base / 20 * self.passive_rank
        } else {
            base
        }
    }
    pub fn melee_kill_heal(&self) -> u32 {
        if self.passive() == "melee_leech" {
            8 + 2 * self.passive_rank
        } else {
            0
        }
    }
}
