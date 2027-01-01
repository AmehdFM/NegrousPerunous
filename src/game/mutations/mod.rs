use super::{
    catalog::GameCatalog,
    models::{ProjectileDefinition, WeaponDefinition},
};
use rand::{SeedableRng, rngs::StdRng, seq::SliceRandom};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Perks {
    pub ids: Vec<String>,
}

impl Perks {
    pub fn choices(&self, catalog: &GameCatalog, seed: u64) -> Vec<String> {
        let mut candidates: Vec<_> = catalog.mutations.iter().map(|m| &m.effect.id).collect();
        candidates.sort_unstable();
        candidates.dedup();
        let mut rng = StdRng::seed_from_u64(seed);
        candidates.shuffle(&mut rng);
        candidates.into_iter().take(3).cloned().collect()
    }

    pub fn has(&self, id: &str) -> bool {
        self.ids.iter().any(|owned| owned == id)
    }

    pub fn stacks(&self, id: &str) -> u32 {
        self.ids.iter().filter(|owned| owned.as_str() == id).count() as u32
    }

    fn factor(&self, id: &str, bonus: f32) -> f32 {
        1.0 + self.stacks(id) as f32 * bonus
    }

    pub fn max_health(&self, base: u32) -> u32 {
        let capacity = base as f32
            + 25.0 * self.stacks("survivor") as f32
            + 100.0 * self.stacks("tank") as f32;
        let loss = 0.7f32.powi(self.stacks("glass_cannon") as i32);
        (capacity * self.factor("steel_heart", 0.5) * loss)
            .round()
            .max(1.0) as u32
    }

    pub fn armor(&self, base: u32) -> u32 {
        base.saturating_add(self.stacks("shielding").saturating_mul(30))
    }

    pub fn speed(&self, base: f32) -> f32 {
        base * self.factor("adrenaline", 0.25) * 0.8f32.powi(self.stacks("tank") as i32)
    }

    pub fn magazine(&self, base: u16) -> u16 {
        (base as f32 * self.factor("extended_mag", 0.25)).round() as u16
    }

    pub fn reserve(&self, base: u16) -> u16 {
        (base as f32 * self.factor("deep_pockets", 0.5)).round() as u16
    }

    pub fn firearm_slots(&self) -> usize {
        2 + usize::from(self.has("third_arm"))
    }

    pub fn rpm(&self, base: u16) -> u16 {
        (base as f32 * self.factor("frenzy", 0.5) * self.factor("easy_trigger", 0.25)).round()
            as u16
    }

    pub fn spread(&self, base: f32) -> f32 {
        base * self.factor("frenzy", 0.3)
    }

    pub fn penetration(&self, base: u8) -> u8 {
        base.saturating_add(self.stacks("piercing_ammo").min(u8::MAX.into()) as u8)
    }

    pub fn reload_ms(&self, base: u16) -> u16 {
        (base as f32 / self.factor("quick_hands", 0.4)).round() as u16
    }

    pub fn cooldown_ms(&self, base: u32) -> u32 {
        (base as f32 * 0.85f32.powi(self.stacks("specialist") as i32)).round() as u32
    }

    pub fn revive_ms(&self, base: u32) -> u32 {
        (base as f32 / self.factor("paramedic", 0.5)).round() as u32
    }

    pub fn damage(&self, base: u32, gun: &WeaponDefinition, critical: bool, low_hp: bool) -> u32 {
        let mut amount =
            base as f32 * self.factor("reinforced_powder", 0.15) * self.factor("glass_cannon", 0.5);
        if low_hp {
            amount *= self.factor("executor", 0.4)
        }
        if critical {
            amount *= self.factor("lethal_precision", 0.5)
        }
        amount *= match gun.projectile {
            ProjectileDefinition::Contact => self.factor("butcher", 0.5),
            ProjectileDefinition::Grenade { .. } => self.factor("demolitionist", 0.5),
            ProjectileDefinition::Hitscan => 1.0,
        };
        if gun.category == "Pistola" {
            amount *= self.factor("gunslinger", 1.0);
        } else {
            amount *= 0.75f32.powi(self.stacks("gunslinger") as i32);
        }
        amount.round() as u32
    }

    pub fn incoming(&self, base: u32, low_hp: bool) -> u32 {
        let mut incoming = base as f32;
        if self.has("iron_skin") {
            incoming *= 0.8
        }
        if low_hp {
            incoming *= 0.75f32.powi(self.stacks("last_breath") as i32)
        }
        (incoming.round() as u32).max(u32::from(base > 0))
    }

    pub fn critical_chance(&self, base: f32) -> f32 {
        (base + 0.15 * self.stacks("keen_eye") as f32).clamp(0.0, 1.0)
    }

    pub fn dodge_chance(&self) -> f32 {
        (0.1 * self.stacks("reflexes") as f32).min(1.0)
    }

    pub fn double_chance(&self) -> f32 {
        (0.15 * self.stacks("double_shot") as f32).min(1.0)
    }

    pub fn recycle_chance(&self) -> f32 {
        (0.2 * self.stacks("recycler") as f32).min(1.0)
    }

    pub fn kill_cash(&self, base: u32) -> u32 {
        (base as f32 * self.factor("greed", 0.25)).round() as u32
    }

    pub fn scrap(&self, base: u32) -> u32 {
        (base as f32 * self.factor("looter", 0.5)).round() as u32
    }

    pub fn leech(&self, damage: u32) -> u32 {
        if self.has("vampirism") {
            damage / 50
        } else {
            0
        }
    }

    pub fn regen_per_second(&self, unhurt_ms: u32) -> u32 {
        if unhurt_ms >= 5000 {
            self.stacks("regeneration").saturating_mul(2)
        } else {
            0
        }
    }

    pub fn consume_second_chance(&mut self) -> bool {
        if let Some(position) = self.ids.iter().position(|id| id == "second_chance") {
            self.ids.remove(position);
            true
        } else {
            false
        }
    }
}
