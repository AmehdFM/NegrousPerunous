use super::status::{Effect, Source};
use super::{arena::Enemy, models::ConstructionDefinition, session::TICKS_PER_SECOND, world};

const GENERATOR_REPAIR_COST: u32 = 10;
const PLAYER_RADIUS: f32 = 10.0;
const ARENA_BOUNDS: [f32; 2] = world::BOUNDS;

#[derive(Debug, Clone)]
pub struct Structure {
    pub id: String,
    pub position: [f32; 2],
    pub health: u32,
    pub max_health: u32,
    pub needs_power: bool,
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

impl Structure {
    pub fn radius(&self) -> f32 {
        match self.id.as_str() {
            "generator" => 18.,
            "barricade" => 13.,
            _ => 12.,
        }
    }

    fn resolve_contact(&self, point: &mut [f32; 2], radius: f32) -> bool {
        let spacing = self.radius() + radius;
        let gap = distance(self.position, *point);
        if gap > spacing + 0.01 {
            return false;
        }
        if self.id != "electric_trap" {
            let direction = if gap < 0.001 {
                [1., 0.]
            } else {
                [
                    (point[0] - self.position[0]) / gap,
                    (point[1] - self.position[1]) / gap,
                ]
            };
            for axis in 0..2 {
                let bound = ARENA_BOUNDS[axis] - radius;
                point[axis] =
                    (self.position[axis] + direction[axis] * spacing).clamp(-bound, bound);
            }
        }
        true
    }

    fn fire(&self, enemies: &mut [Enemy]) {
        match self.id.as_str() {
            "turret" => {
                if let Some((_, enemy)) = enemies
                    .iter_mut()
                    .filter(|e| e.health > 0)
                    .map(|e| (distance(e.position, self.position), e))
                    .filter(|(d, e)| *d <= 235. && world::clear(self.position, e.position))
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                {
                    enemy.inflict(32, Source::Trap);
                }
            }
            "electric_trap" => {
                for enemy in enemies {
                    if distance(self.position, enemy.position) <= self.radius() + enemy.radius() {
                        enemy.inflict(55, Source::Trap);
                        enemy.afflict(Effect::Shock, Source::Trap, 2 * TICKS_PER_SECOND);
                    }
                }
            }
            _ => {}
        }
    }
}

#[derive(Debug, Clone)]
pub struct Defenses {
    pub scrap: u32,
    pub structures: Vec<Structure>,
    elapsed: u32,
}

impl Default for Defenses {
    fn default() -> Self {
        Self {
            scrap: 60,
            structures: vec![Structure {
                id: "generator".into(),
                position: [0., 90.],
                health: 500,
                max_health: 500,
                needs_power: false,
            }],
            elapsed: 0,
        }
    }
}

impl Defenses {
    pub fn powered(&self) -> bool {
        self.structures
            .iter()
            .any(|s| s.id == "generator" && s.health > 0)
    }

    pub fn place(
        &mut self,
        kind: &ConstructionDefinition,
        position: [f32; 2],
        player: [f32; 2],
    ) -> Result<(), String> {
        if kind.id == "generator" || kind.health == 0 {
            return Err("Estructura inválida".into());
        }
        let structure = Structure {
            id: kind.id.clone(),
            position,
            health: kind.health,
            max_health: kind.health,
            needs_power: kind.needs_power,
        };
        let radius = structure.radius();
        if position
            .iter()
            .zip(ARENA_BOUNDS)
            .any(|(coord, limit)| !coord.is_finite() || coord.abs() + radius > limit)
            || !player.iter().all(|v| v.is_finite())
        {
            return Err("Terreno no válido".into());
        }
        if !world::fits(position, radius) {
            return Err("No se puede construir en un muro".into());
        }
        if distance(player, position) < radius + PLAYER_RADIUS {
            return Err("Demasiado cerca del jugador".into());
        }
        if (0..world::SECTORS.len()).any(|sector| {
            (0..world::DOOR_OFFSETS.len())
                .any(|index| distance(world::door(sector, index), position) < radius + 20.)
        }) {
            return Err("Entrada de la horda bloqueada".into());
        }
        if self
            .structures
            .iter()
            .any(|s| distance(s.position, position) < radius + s.radius())
        {
            return Err("Espacio ocupado".into());
        }
        self.scrap = self
            .scrap
            .checked_sub(kind.scrap_cost)
            .ok_or("Chatarra insuficiente")?;
        self.structures.push(structure);
        Ok(())
    }

    pub fn repair_all(&mut self) {
        for structure in &mut self.structures {
            structure.health = structure.max_health;
        }
    }

    pub fn repair_generator(&mut self) -> Result<(), String> {
        self.repair_at_cost(GENERATOR_REPAIR_COST)
    }
    fn repair_at_cost(&mut self, cost: u32) -> Result<(), String> {
        let generator = self
            .structures
            .iter_mut()
            .find(|s| s.id == "generator")
            .ok_or("Generador ausente")?;
        if generator.health == generator.max_health {
            return Err("Generador en perfecto estado".into());
        }
        self.scrap = self
            .scrap
            .checked_sub(cost)
            .ok_or("Chatarra insuficiente")?;
        generator.health = generator.max_health;
        Ok(())
    }

    pub fn resolve_player(&self, player: &mut [f32; 2]) {
        for s in &self.structures {
            if s.health > 0 {
                s.resolve_contact(player, PLAYER_RADIUS);
            }
        }
    }

    pub fn tick(&mut self, enemies: &mut [Enemy]) {
        let strike = self.elapsed.is_multiple_of(TICKS_PER_SECOND);
        let fire = self.elapsed.is_multiple_of(TICKS_PER_SECOND / 5);
        self.elapsed = self.elapsed.wrapping_add(1);
        for structure in &mut self.structures {
            if structure.health == 0 {
                continue;
            }
            for enemy in enemies.iter_mut().filter(|e| e.health > 0) {
                let radius = enemy.radius();
                let touching = structure.resolve_contact(&mut enemy.position, radius);
                if touching {
                    world::resolve(&mut enemy.position, radius);
                }
                if touching && strike && !enemy.statuses.disabled() {
                    structure.health = structure.health.saturating_sub(enemy.damage);
                    if structure.health == 0 {
                        break;
                    }
                }
            }
        }
        self.structures
            .retain(|s| s.id == "generator" || s.health > 0);
        if fire {
            let powered = self.powered();
            for structure in &self.structures {
                if !structure.needs_power || powered {
                    structure.fire(enemies);
                }
            }
        }
    }
}

impl super::arena::Arena {
    pub fn generator_repair_cost(&self) -> u32 {
        self.abilities.repair_cost(GENERATOR_REPAIR_COST)
    }
    pub fn repair_generator(&mut self) -> Result<(), String> {
        self.defenses.repair_at_cost(self.generator_repair_cost())
    }

    pub fn build(
        &mut self,
        kind: &ConstructionDefinition,
        position: [f32; 2],
    ) -> Result<(), String> {
        use super::economy::{BOXES, FIXED_STATIONS};
        if self.outcome.is_some() {
            return Err("Partida terminada".into());
        }
        if !world::clear(self.player, position) {
            return Err("Hay un muro en medio".into());
        }
        if BOXES
            .into_iter()
            .chain(FIXED_STATIONS.into_iter().map(|(_, p)| p))
            .any(|station| distance(position, station) < 32.)
        {
            return Err("Acceso a estación ocupado".into());
        }
        if self
            .enemies
            .iter()
            .any(|e| distance(position, e.position) < e.radius() + 13.)
        {
            return Err("Hay un enemigo en esa posición".into());
        }
        self.defenses.place(kind, position, self.player)
    }
}
