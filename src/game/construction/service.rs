use super::*;
use crate::game::arena::Arena;

#[derive(Clone, Copy)]
pub enum Service {
    Repair,
    Upgrade,
    Dismantle,
    Rotate,
    Refuel,
}

impl Structure {
    pub fn upgrade_cost(&self) -> u32 {
        12 * self.level
    }
    pub fn refund(&self) -> u32 {
        self.invested / 2
    }
    pub fn fixed(&self) -> bool {
        self.id == "generator" && self.position == [0., 90.]
    }
    pub fn fuel_capacity(&self) -> u32 {
        180 + 60 * (self.level - 1)
    }
    pub fn refuel_cost(&self) -> u32 {
        (self.fuel_capacity() - self.fuel).min(60).div_ceil(10)
    }
}

impl Arena {
    pub fn nearby_defense(&self, aim: [f32; 2]) -> Option<&Structure> {
        self.defenses
            .structures
            .iter()
            .filter(|s| {
                distance(s.position, self.player) <= 78.
                    && self.environment.clear(self.player, s.position)
            })
            .min_by(|a, b| distance(aim, a.position).total_cmp(&distance(aim, b.position)))
    }

    pub fn service(&mut self, position: [f32; 2], action: Service) -> Result<String, String> {
        if self.outcome.is_some()
            || distance(self.player, position) > 78.
            || !self.environment.clear(self.player, position)
        {
            return Err("Fuera de alcance".into());
        }
        let repair = self.generator_repair_cost();
        let defenses = &mut self.defenses;
        let index = defenses
            .structures
            .iter()
            .position(|s| s.position == position)
            .ok_or("Estructura ausente")?;
        let s = &mut defenses.structures[index];
        let cost = match action {
            Service::Dismantle if !s.fixed() => {
                let refund = s.refund();
                defenses.structures.remove(index);
                defenses.scrap = defenses.scrap.saturating_add(refund);
                return Ok(format!("Recuperaste {refund} de chatarra"));
            }
            Service::Dismantle => return Err("Generador central fijo".into()),
            Service::Rotate => {
                s.rotation = (s.rotation + 1) % 4;
                return Ok("Estructura girada".into());
            }
            Service::Repair if s.health < s.max_health => repair,
            Service::Repair => return Err("En perfecto estado".into()),
            Service::Refuel if s.id == "generator" && s.fuel < s.fuel_capacity() => s.refuel_cost(),
            Service::Refuel => return Err("No requiere combustible".into()),
            Service::Upgrade if s.health == 0 => return Err("Repara antes de mejorar".into()),
            Service::Upgrade if s.level < 3 => s.upgrade_cost(),
            Service::Upgrade => return Err("Nivel máximo".into()),
        };
        defenses.scrap = defenses
            .scrap
            .checked_sub(cost)
            .ok_or("Chatarra insuficiente")?;
        match action {
            Service::Repair => {
                s.health = s.max_health;
                Ok("Reparación completa".into())
            }
            Service::Refuel => {
                s.fuel = (s.fuel + 60).min(s.fuel_capacity());
                Ok(format!("Combustible · {} s", s.fuel))
            }
            Service::Upgrade => {
                s.level += 1;
                s.invested += cost;
                s.max_health += s.max_health / 2;
                s.health = s.max_health;
                Ok(format!("Mejora a nivel {}", s.level))
            }
            _ => unreachable!(),
        }
    }

    pub fn tick_medical_station(&mut self) {
        if self.health == 0
            || self.health >= self.max_health
            || !self.defenses.elapsed.is_multiple_of(TICKS_PER_SECOND)
        {
            return;
        }
        let level = self
            .defenses
            .structures
            .iter()
            .filter(|s| {
                s.id == "medical_post"
                    && s.health > 0
                    && distance(s.position, self.player) <= 75.
                    && self.defenses.powered_at(s.position)
                    && self.environment.clear(s.position, self.player)
            })
            .map(|s| s.level)
            .max()
            .unwrap_or_default();
        self.health = (self.health + 3 * level).min(self.max_health);
    }
}
