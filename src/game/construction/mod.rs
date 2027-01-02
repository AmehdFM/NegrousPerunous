use super::status::{Effect, Source};
use super::{arena::Enemy, models::ConstructionDefinition, session::TICKS_PER_SECOND, world};

mod service;
pub use service::Service;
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
    pub level: u32,
    pub fuel: u32,
    pub rotation: u8,
    invested: u32,
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn footprint(id: &str) -> f32 {
    match id {
        "generator" | "generator_kit" => 18.,
        "barricade" | "reinforced_gate" => 13.,
        _ => 12.,
    }
}

pub fn direction(rotation: u8) -> [f32; 2] {
    [[1., 0.], [0., -1.], [-1., 0.], [0., 1.]][rotation as usize % 4]
}
impl Structure {
    pub fn radius(&self) -> f32 {
        footprint(&self.id)
    }
    pub fn direction(&self) -> [f32; 2] {
        direction(self.rotation)
    }
    fn resolve_contact(&self, point: &mut [f32; 2], radius: f32) -> bool {
        let spacing = self.radius() + radius;
        let gap = distance(self.position, *point);
        if gap > spacing + 0.01 {
            return false;
        }
        if !matches!(self.id.as_str(), "electric_trap" | "mechanical_trap") {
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

    fn fire(&self, enemies: &mut [Enemy], clear: &impl Fn([f32; 2], [f32; 2]) -> bool) {
        match self.id.as_str() {
            "turret" => {
                if let Some((_, enemy)) = enemies
                    .iter_mut()
                    .filter(|e| e.health > 0)
                    .map(|e| (distance(e.position, self.position), e))
                    .filter(|(d, e)| {
                        let [dx, dy] = self.direction();
                        *d <= 235.
                            && (e.position[0] - self.position[0]) * dx
                                + (e.position[1] - self.position[1]) * dy
                                >= 0.
                            && clear(self.position, e.position)
                    })
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                {
                    enemy.inflict(32 + 12 * (self.level - 1), Source::Trap);
                }
            }
            "electric_trap" | "mechanical_trap" => {
                for enemy in enemies {
                    if distance(self.position, enemy.position) <= self.radius() + enemy.radius() {
                        if self.id == "mechanical_trap" {
                            enemy.inflict(28 + 10 * (self.level - 1), Source::Trap);
                            continue;
                        }
                        enemy.inflict(55 + 20 * (self.level - 1), Source::Trap);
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
    pub rotation: u8,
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
                level: 1,
                fuel: 180,
                rotation: 0,
                invested: 0,
            }],
            elapsed: 0,
            rotation: 0,
        }
    }
}

impl Defenses {
    pub fn powered(&self) -> bool {
        self.powered_at([0., 0.])
    }
    pub fn powered_at(&self, position: [f32; 2]) -> bool {
        let zone = world::sector_index(position);
        self.structures.iter().any(|s| {
            s.id == "generator"
                && s.health > 0
                && s.fuel > 0
                && world::sector_index(s.position) == zone
        })
    }
    pub fn rotate_plan(&mut self) {
        self.rotation = (self.rotation + 1) % 4;
    }

    pub fn place(
        &mut self,
        kind: &ConstructionDefinition,
        position: [f32; 2],
        player: [f32; 2],
    ) -> Result<(), String> {
        self.validate(kind, position, player)?;
        self.scrap -= kind.scrap_cost;
        self.structures.push(Structure {
            id: if kind.id == "generator_kit" {
                "generator".into()
            } else {
                kind.id.clone()
            },
            position,
            health: kind.health,
            max_health: kind.health,
            needs_power: kind.needs_power,
            level: 1,
            fuel: if kind.id == "generator_kit" { 180 } else { 0 },
            rotation: self.rotation,
            invested: kind.scrap_cost,
        });
        Ok(())
    }
    fn validate(
        &self,
        kind: &ConstructionDefinition,
        position: [f32; 2],
        player: [f32; 2],
    ) -> Result<(), String> {
        if kind.id == "generator" || kind.health == 0 {
            return Err("Estructura inválida".into());
        }
        if kind.id == "generator_kit"
            && self.structures.iter().any(|s| {
                s.id == "generator"
                    && world::sector_index(position) == world::sector_index(s.position)
            })
        {
            return Err("Ya hay generador en el sector".into());
        }
        let radius = footprint(&kind.id);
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
        if self.scrap < kind.scrap_cost {
            return Err("Chatarra insuficiente".into());
        }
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
            if s.health > 0 && s.id != "reinforced_gate" {
                s.resolve_contact(player, PLAYER_RADIUS);
            }
        }
    }

    pub fn tick(&mut self, enemies: &mut [Enemy]) {
        self.tick_with_visibility(enemies, world::clear)
    }
    pub fn tick_with_visibility(
        &mut self,
        enemies: &mut [Enemy],
        clear: impl Fn([f32; 2], [f32; 2]) -> bool,
    ) {
        let strike = self.elapsed.is_multiple_of(TICKS_PER_SECOND);
        let fire = self.elapsed.is_multiple_of(TICKS_PER_SECOND / 5);
        self.elapsed = self.elapsed.wrapping_add(1);
        for structure in &mut self.structures {
            if structure.health == 0 {
                continue;
            }
            if structure.id == "generator" && self.elapsed.is_multiple_of(TICKS_PER_SECOND) {
                structure.fuel = structure.fuel.saturating_sub(1);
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
            for structure in &self.structures {
                if !structure.needs_power || self.powered_at(structure.position) {
                    structure.fire(enemies, &clear);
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
        self.check_build(kind, position)?;
        self.defenses.place(kind, position, self.player)
    }
    pub fn check_build(
        &self,
        kind: &ConstructionDefinition,
        position: [f32; 2],
    ) -> Result<(), String> {
        use super::economy::{BOXES, FIXED_STATIONS};
        self.defenses.validate(kind, position, self.player)?;
        if self.environment.blocked(position, footprint(&kind.id)) {
            return Err("Obstáculo en el terreno".into());
        }
        if self.outcome.is_some() {
            return Err("Partida terminada".into());
        }
        if !self.environment.clear(self.player, position) {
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
            .any(|e| distance(position, e.position) < e.radius() + footprint(&kind.id))
        {
            return Err("Hay un enemigo en esa posición".into());
        }
        Ok(())
    }
}
