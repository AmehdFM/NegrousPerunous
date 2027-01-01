use super::{catalog::GameCatalog, models::Difficulty};

pub const ACTIVE_LIMIT: usize = 25;
const GROUP_LIMIT: usize = 4;
const SPAWN_INTERVAL_MS: u32 = 1200;

impl Default for Difficulty {
    fn default() -> Self {
        Self {
            health_multiplier: 1.0,
            damage_multiplier: 1.0,
            count_multiplier: 1.0,
            income_multiplier: 1.0,
            break_seconds: 20,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Spawn {
    pub id: String,
    pub health: u32,
    pub damage: u32,
    pub speed: f32,
    pub boss: bool,
}

#[derive(Debug, Clone)]
pub struct WaveScheduler {
    roster: Vec<Spawn>,
    boss: Option<Spawn>,
    remaining: usize,
    emitted: usize,
    wait_ms: u32,
}

fn scaled(base: u32, multiplier: f32) -> u32 {
    (base as f32 * multiplier).round().max(1.0) as u32
}

impl WaveScheduler {
    pub fn new(
        number: u32,
        catalog: &GameCatalog,
        difficulty: Difficulty,
        players: u8,
    ) -> Result<Self, String> {
        if number == 0
            || players == 0
            || [
                difficulty.count_multiplier,
                difficulty.health_multiplier,
                difficulty.damage_multiplier,
            ]
            .iter()
            .any(|n| !n.is_finite() || *n <= 0.0)
        {
            return Err("Dificultad o participantes inválidos".into());
        }
        let final_template = catalog.waves.last().ok_or("Faltan las oleadas iniciales")?;
        let extra_rounds = number.saturating_sub(u32::from(final_template.number));
        let wave = if extra_rounds == 0 {
            catalog.waves.iter().find(|w| u32::from(w.number) == number)
        } else if number.is_multiple_of(5) {
            let bosses: Vec<_> = catalog.waves.iter().filter(|w| w.boss.is_some()).collect();
            let index = (number / 5 - 1) as usize % bosses.len().max(1);
            bosses.get(index).copied()
        } else {
            catalog.waves.iter().rfind(|w| w.boss.is_none())
        }
        .unwrap_or(final_template);
        let group_total = u32::from(wave.count).saturating_add(extra_rounds.saturating_mul(5));
        let extra_players = f32::from(players - 1);
        let rounds = (number - 1) as f32;
        let health =
            difficulty.health_multiplier * (1.0 + 0.1 * rounds) * (1.0 + 0.1 * extra_players);
        let damage = difficulty.damage_multiplier * (1.0 + 0.05 * rounds);
        let count = difficulty.count_multiplier * (1.0 + 0.5 * extra_players);
        let roster: Vec<_> = catalog
            .enemies
            .iter()
            .filter(|e| u32::from(e.debut) <= number)
            .map(|e| Spawn {
                id: e.id.clone(),
                health: scaled(e.health, health),
                damage: scaled(e.damage, damage),
                speed: e.speed,
                boss: false,
            })
            .collect();
        if roster.is_empty() {
            return Err("La oleada no tiene enemigos disponibles".into());
        }
        let boss = if let Some(id) = &wave.boss {
            let definition = catalog
                .bosses
                .iter()
                .find(|b| b.id == *id)
                .ok_or_else(|| format!("Jefe desconocido {id}"))?;
            Some(Spawn {
                id: id.clone(),
                health: scaled(definition.health, health),
                damage: scaled(50, damage),
                speed: 55.0,
                boss: true,
            })
        } else {
            None
        };
        Ok(Self {
            roster,
            boss,
            remaining: scaled(group_total, count) as usize,
            emitted: 0,
            wait_ms: 0,
        })
    }

    pub fn advance(&mut self, elapsed_ms: u32, active_count: usize) -> Vec<Spawn> {
        self.wait_ms = self.wait_ms.saturating_sub(elapsed_ms);
        let capacity = ACTIVE_LIMIT.saturating_sub(active_count).min(GROUP_LIMIT);
        if self.wait_ms > 0 || capacity == 0 || (self.remaining == 0 && self.boss.is_none()) {
            return Vec::new();
        }
        let mut group = Vec::with_capacity(capacity);
        if let Some(boss) = self.boss.take() {
            group.push(boss);
        }
        while group.len() < capacity && self.remaining > 0 {
            let index = if self.emitted.is_multiple_of(2) || self.roster.len() == 1 {
                0
            } else {
                1 + (self.emitted / 2) % (self.roster.len() - 1)
            };
            group.push(self.roster[index].clone());
            self.emitted += 1;
            self.remaining -= 1;
        }
        self.wait_ms = SPAWN_INTERVAL_MS;
        group
    }

    pub fn complete(&self, active_count: usize) -> bool {
        self.remaining == 0 && self.boss.is_none() && active_count == 0
    }
}
