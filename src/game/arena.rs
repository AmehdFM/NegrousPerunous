mod damage;
pub mod environment;
pub mod movement;
pub mod targeting;
use super::status::{Effect, Source, Statuses};
mod ballistics;
pub mod ordnance;
pub mod skills;
pub use ballistics::Impact;
mod loadout;
pub mod loot;
use super::{
    abilities::{AbilityKit, SkillAction},
    catalog::GameCatalog,
    events::{EventKind, WaveEvent},
    models::WeaponDefinition,
    session::{PlayerCommand, TICKS_PER_SECOND},
    waves::{Level, Modifier, Spawn, Special, WaveScheduler},
    world,
};

const PLAYER_RADIUS: f32 = 10.0;
const HALF_WIDTH: f32 = world::BOUNDS[0];
const HALF_HEIGHT: f32 = world::BOUNDS[1];
const PLAYER_SPEED: f32 = 158.0;
mod enemies;
pub use enemies::{Elite, Enemy, Warning};

#[derive(Debug, Clone)]
pub struct Acid {
    pub position: [f32; 2],
    pub radius: f32,
    pub landing: [f32; 2],
    damage: u32,
    flight_ticks: u32,
    life_ticks: u32,
}

impl Acid {
    fn launch(position: [f32; 2], landing: [f32; 2], damage: u32) -> Self {
        let flight_ticks = TICKS_PER_SECOND;
        Self {
            position,
            landing,
            damage,
            flight_ticks,
            radius: 4.0,
            life_ticks: flight_ticks + 3 * TICKS_PER_SECOND,
        }
    }

    pub fn airborne(&self) -> bool {
        self.flight_ticks > 0
    }

    fn tick(&mut self, env: &environment::Environment, player: [f32; 2]) -> u32 {
        self.life_ticks = self.life_ticks.saturating_sub(1);
        if self.airborne() {
            let direction = displacement(self.position, self.landing);
            move_along(
                &mut self.position,
                direction,
                1.0 / self.flight_ticks as f32,
            );
            self.flight_ticks -= 1;
        }
        if self.airborne() {
            return 0;
        }
        self.radius = 24.0;
        if length(displacement(self.position, player)) <= self.radius + PLAYER_RADIUS
            && env.clear(self.position, player)
        {
            if self.life_ticks == 3 * TICKS_PER_SECOND {
                self.damage
            } else {
                self.damage.div_ceil(3)
            }
        } else {
            0
        }
    }
}

#[derive(Debug, Clone)]
pub struct Arena {
    pub player: [f32; 2],
    pub stamina: movement::Stamina,
    pub explored: [bool; 9],
    pub loot: loot::Loot,
    pub stations: super::economy::Stations,
    pub defenses: super::construction::Defenses,
    pub perks: super::mutations::Perks,
    pub choices: Vec<String>,
    pub loadout: Vec<super::models::WeaponInstance>,
    pub slot: usize,
    base_health: u32,
    unhurt_ms: u32,
    pub health: u32,
    pub max_health: u32,
    pub armor: u32,
    pub magazine: u16,
    pub enemies: Vec<Enemy>,
    pub acid: Vec<Acid>,
    pub wave: u32,
    pub environment: environment::Environment,
    pub last_damage_position: Option<[f32; 2]>,
    pub noise: targeting::Noise,
    pub level: Level,
    pub modifier: Modifier,
    pub special: Special,
    pub event: WaveEvent,
    income_multiplier: f32,
    pub kills: u32,
    pub outcome: Option<bool>,
    pub remaining_break_ticks: u32,
    pub reload_ticks: u32,
    pub reload_duration: u32,
    pub last_weapon_id: String,
    pub recoil: f32,
    pub impacts: Vec<Impact>,
    pub gear: super::gear::Gear,
    pub ordnance: ordnance::Ordnance,
    pub traces: Vec<ballistics::Trace>,
    pub weapon: String,
    pub aim: [f32; 2],
    pub flash_ticks: u32,
    pub cash: u32,
    pub abilities: AbilityKit,
    pub player_id: super::session::PlayerId,
    pub summons: Vec<skills::Summon>,
    pub statuses: Statuses,
    pub last_damage: Option<Source>,
    pub(crate) capacity: u16,
    pub total_shots: u32,
    pub critical_kills: u32,
    pub recent_kills: std::collections::VecDeque<String>,
    pub casualty_types: Vec<(String, f32)>,
    pub casualties: Vec<[f32; 2]>,
    scheduler: WaveScheduler,
    navigation: world::FlowField,
    pub tick_number: u32,
    pub(crate) fire_ticks: u32,
    invulnerability_ticks: u32,
    door: usize,
}

fn displacement(from: [f32; 2], to: [f32; 2]) -> [f32; 2] {
    [to[0] - from[0], to[1] - from[1]]
}

fn length([x, y]: [f32; 2]) -> f32 {
    x.hypot(y)
}

fn limit_position(point: &mut [f32; 2], radius: f32) {
    point[0] = point[0].clamp(-HALF_WIDTH + radius, HALF_WIDTH - radius);
    point[1] = point[1].clamp(-HALF_HEIGHT + radius, HALF_HEIGHT - radius);
}

fn move_along(position: &mut [f32; 2], direction: [f32; 2], distance: f32) {
    position[0] += direction[0] * distance;
    position[1] += direction[1] * distance;
}

impl Arena {
    pub fn new(catalog: &GameCatalog, character: usize) -> Self {
        Self::configured(catalog, character, Level::default(), Modifier::default())
    }
    pub fn configured(
        catalog: &GameCatalog,
        character: usize,
        level: Level,
        modifier: Modifier,
    ) -> Self {
        let difficulty = modifier.adjust(level.difficulty());
        let profile = catalog
            .characters
            .get(character)
            .unwrap_or(&catalog.characters[0]);
        let gun = catalog.weapons.iter().find(|g| g.id == "glock_17").unwrap();
        Self {
            player: [0., 0.],
            stamina: Default::default(),
            explored: [false, false, false, false, true, false, false, false, false],
            loot: Default::default(),
            stations: Default::default(),
            defenses: Default::default(),
            perks: Default::default(),
            choices: vec![],
            loadout: vec![super::economy::equip_base(gun)],
            slot: 0,
            base_health: profile.health,
            unhurt_ms: 0,
            health: profile.health,
            max_health: profile.health,
            armor: 0,
            magazine: gun.magazine,
            enemies: Vec::new(),
            acid: Vec::new(),
            wave: 1,
            level,
            modifier,
            special: Special::for_wave(1),
            event: Default::default(),
            environment: Default::default(),
            last_damage_position: None,
            noise: Default::default(),
            income_multiplier: difficulty.income_multiplier,
            kills: 0,
            outcome: None,
            remaining_break_ticks: 10 * TICKS_PER_SECOND,
            reload_ticks: 0,
            reload_duration: 0,
            last_weapon_id: String::new(),
            recoil: 0.,
            impacts: Vec::new(),
            gear: Default::default(),
            ordnance: Default::default(),
            traces: Vec::with_capacity(16),
            weapon: gun.id.clone(),
            aim: [1., 0.],
            flash_ticks: 0,
            cash: 1500,
            abilities: AbilityKit::new(catalog, &profile.id).expect("validated character"),
            player_id: 1,
            summons: Vec::new(),
            statuses: Statuses::default(),
            last_damage: None,
            capacity: gun.magazine,
            total_shots: 0,
            recent_kills: Default::default(),
            critical_kills: 0,
            casualty_types: vec![],
            casualties: Vec::new(),
            navigation: Default::default(),
            scheduler: WaveScheduler::new(1, catalog, difficulty, 1)
                .expect("validated opening wave"),
            tick_number: 0,
            fire_ticks: 0,
            invulnerability_ticks: 0,
            door: 0,
        }
    }

    pub fn active(&mut self) {
        if self.outcome.is_none()
            && let Some(action) = self.abilities.active()
        {
            self.perform(action);
        }
    }

    pub fn ultimate(&mut self) {
        if self.outcome.is_none()
            && let Some(action) = self.abilities.ultimate()
        {
            self.perform(action);
        }
    }

    pub fn tick(&mut self, catalog: &GameCatalog, input: PlayerCommand) {
        if self.outcome.is_some() {
            return;
        }
        let gun = if self.capacity > 0 && self.magazine == 0 && self.loadout[self.slot].reserve == 0
        {
            catalog
                .weapons
                .iter()
                .find(|g| g.id == "knife")
                .unwrap()
                .clone()
        } else {
            self.weapon_stats(catalog)
        };
        self.recover_aim();
        self.casualties.clear();
        self.casualty_types.clear();
        self.tick_number = self.tick_number.wrapping_add(1);
        self.invulnerability_ticks = self.invulnerability_ticks.saturating_sub(1);
        self.flash_ticks = self.flash_ticks.saturating_sub(1);
        let health_before = self.health;
        self.tick_statuses();
        self.resolve_health();
        if self.outcome.is_some() {
            return;
        }
        self.walk(input, gun.mobility);
        self.discover_sector();
        let direction = length(input.aim);
        if direction.is_finite() && direction > 0.001 {
            self.aim = input.aim.map(|v| v / direction);
        }
        let elapsed = 1000 / TICKS_PER_SECOND + u32::from(self.tick_number.is_multiple_of(3));
        self.tick_skills(elapsed);
        self.stations.tick();
        self.tick_loot(catalog);
        self.remaining_break_ticks = self.remaining_break_ticks.saturating_sub(1);
        if self.remaining_break_ticks == 0 {
            self.spawn_group(elapsed);
        }
        self.tick_ordnance();
        for blast in &self.ordnance.blasts {
            if blast.age == 0 {
                self.noise.emit(blast.position, 650.);
            }
        }
        if !self.statuses.disabled() {
            self.fire(&gun, input);
        }
        self.tick_environment();
        self.resolve_health();
        if self.outcome.is_some() {
            return;
        }
        self.defenses
            .tick_with_visibility(&mut self.enemies, |from, to| {
                self.environment.clear(from, to)
            });
        self.tick_medical_station();

        self.remove_dead(catalog);
        self.move_enemies();
        self.tick_acid();
        if self.health < health_before {
            self.unhurt_ms = 0;
        } else {
            self.unhurt_ms = self.unhurt_ms.saturating_add(elapsed);
        }
        if self.health > 0 && self.tick_number.is_multiple_of(TICKS_PER_SECOND) {
            self.health =
                (self.health + self.perks.regen_per_second(self.unhurt_ms)).min(self.max_health);
        }
        self.remove_dead(catalog);
        self.resolve_health();
        if self.outcome.is_none() && self.remaining_break_ticks == 0 {
            let cleared = self.scheduler.complete(self.enemies.len());
            let bonus = self.event.advance(cleared);
            if bonus > 0 {
                self.cash = self.cash.saturating_add(bonus);
                self.loot.announce(format!("Desafío superado +$ {bonus}"));
            }
            if cleared {
                self.finish_wave(catalog);
            }
        }
    }

    fn spawn_group(&mut self, elapsed: u32) {
        for spawn in self.scheduler.advance_adaptive(
            elapsed,
            self.enemies.len(),
            self.health as f32 / self.max_health as f32,
        ) {
            let sector = world::sector_index(self.player);
            let (index, position) = (0..world::DOOR_OFFSETS.len())
                .map(|step| (self.door + step) % world::DOOR_OFFSETS.len())
                .map(|index| (index, world::door(sector, index)))
                .find(|(_, position)| {
                    (150.0..=620.0).contains(&length(displacement(*position, self.player)))
                })
                .expect("every sector has multiple safe entrances");
            self.door = (index + 1) % world::DOOR_OFFSETS.len();
            let mut enemy = Enemy::spawn(spawn, position, self.wave, self.door);
            enemy.spawn_tick = self.tick_number;
            self.enemies.push(enemy);
        }
    }

    fn fire(&mut self, gun: &WeaponDefinition, input: PlayerCommand) {
        self.fire_ticks = self.fire_ticks.saturating_sub(1);
        if self.reload_ticks > 0 {
            self.reload_ticks -= 1;
            if self.reload_ticks == 0 {
                let reserve = &mut self.loadout[self.slot].reserve;
                let added = (gun.magazine - self.magazine).min(*reserve);
                *reserve -= added;
                self.magazine += added;
            }
            return;
        }
        if !Self::melee(gun)
            && (self.magazine == 0 || (input.reload && self.magazine < gun.magazine))
        {
            if self.loadout[self.slot].reserve == 0 {
                return;
            }
            self.reload_ticks = (u32::from(gun.reload_ms) * TICKS_PER_SECOND)
                .div_ceil(1000)
                .max(1);
            self.reload_duration = self.reload_ticks;
            return;
        }
        if !input.fire || self.fire_ticks > 0 {
            return;
        }
        self.fire_ticks = (60 * TICKS_PER_SECOND).div_ceil(u32::from(gun.rpm));
        if !Self::melee(gun) {
            self.noise.emit(self.player, 420.);
            if self.event.kind == EventKind::Overdrive {
                self.fire_ticks = (self.fire_ticks * 2).div_ceil(3);
            }
        }
        let offset = self.shot_offset(gun);
        self.flash_ticks = if Self::melee(gun) { 0 } else { 2 };
        if !self.loot.active("overload")
            && !Self::melee(gun)
            && !self.abilities.running(SkillAction::InfiniteAmmo)
        {
            self.magazine -= 1
        }
        self.total_shots = self.total_shots.wrapping_add(1);
        let modifier = |key: &str| {
            self.loadout[self.slot]
                .modifiers
                .iter()
                .filter(|m| m.effect_id == key)
                .map(|m| m.magnitude)
                .sum::<f32>()
        };
        let critical = rand::random::<f32>()
            < self
                .perks
                .critical_chance(0.10 + modifier("critical_chance"));
        let execute = modifier("execution");
        let mut damage = gun.damage;
        if rand::random::<f32>() < self.perks.double_chance() {
            damage *= 2;
        }
        if critical {
            damage = (damage as f32 * self.abilities.crit_multiplier()) as u32;
        }
        if self.abilities.running(SkillAction::MarkTargets)
            || self.abilities.running(SkillAction::Fury)
        {
            damage *= 2;
        }
        let mut healed = 0;
        for pellet in 0..gun.pellets {
            let angle = offset
                + if gun.pellets > 1 {
                    (pellet as f32 / (gun.pellets - 1) as f32 - 0.5)
                        * gun.spread_degrees.to_radians()
                } else {
                    0.
                };
            let (sin, cos) = angle.sin_cos();
            let dx = self.aim[0] * cos - self.aim[1] * sin;
            let dy = self.aim[1] * cos + self.aim[0] * sin;
            let direction = [dx, dy];
            if let super::models::ProjectileDefinition::Grenade { speed, radius } = gun.projectile {
                self.launch_round(
                    direction,
                    speed,
                    radius,
                    gun.range,
                    self.perks.damage(damage, gun, critical, false),
                    critical,
                );
                return;
            }
            let reach = self
                .environment
                .ray_distance(self.player, direction, gun.range, 0.);
            let mut hits: Vec<_> = self
                .enemies
                .iter_mut()
                .filter_map(|e| {
                    let [x, y] = displacement(self.player, e.position);
                    let forward = x * dx + y * dy;
                    let offset = (x * dy - y * dx).abs();
                    (e.health > 0
                        && forward > 0.
                        && forward <= reach
                        && offset <= e.radius() + 3.
                        && self.environment.clear(self.player, e.position))
                    .then_some((forward, e))
                })
                .collect();
            hits.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
            let count = if self.abilities.running(SkillAction::PiercingShots) {
                hits.len()
            } else {
                1 + gun.penetration as usize
            };
            if !Self::melee(gun) {
                let distance = count
                    .checked_sub(1)
                    .and_then(|n| hits.get(n))
                    .map_or(reach, |hit| hit.0);
                self.traces.push(ballistics::Trace {
                    start: self.player,
                    end: [
                        self.player[0] + dx * distance,
                        self.player[1] + dy * distance,
                    ],
                    wall: distance == reach && reach < gun.range,
                });
            }
            if hits.len() < count || self.abilities.running(SkillAction::PiercingShots) {
                self.environment
                    .strike(self.player, direction, reach, damage);
            }
            for (_, e) in hits.into_iter().take(count) {
                let low = e.health <= e.maximum_health / 3;
                let base = if low {
                    (damage as f32 * (1. + execute)) as u32
                } else {
                    damage
                };
                let amount = if self.loot.active("extermination") && !e.boss {
                    e.health
                } else {
                    self.perks.damage(base, gun, critical, low)
                };
                let dealt = e.inflict(amount, Source::Weapon);
                if Self::melee(gun) || critical {
                    e.afflict(Effect::Bleed, Source::Weapon, 3 * TICKS_PER_SECOND);
                }
                e.critical_kill = critical && e.health == 0;
                ballistics::record(&mut self.impacts, e.position, dealt, critical);
                healed += self.perks.leech(dealt);
                if Self::melee(gun) && e.health == 0 {
                    healed += self.abilities.melee_kill_heal();
                }
            }
        }
        self.health = (self.health + healed).min(self.max_health);
    }

    fn remove_dead(&mut self, catalog: &GameCatalog) {
        self.enemies.retain(|e| {
            if e.health > 0 {
                return true;
            }
            self.loot.roll(e.position, catalog.powerups.len());
            self.casualties.push(e.position);
            self.casualty_types.push((e.id.clone(), e.radius()));
            self.critical_kills = self
                .critical_kills
                .saturating_add(u32::from(e.critical_kill));
            if self.recent_kills.len() >= 4 {
                self.recent_kills.pop_front();
            }
            let name = catalog
                .enemies
                .iter()
                .find(|x| x.id == e.id)
                .map(|x| &x.name)
                .or_else(|| {
                    catalog
                        .bosses
                        .iter()
                        .find(|x| x.id == e.id)
                        .map(|x| &x.name)
                })
                .unwrap_or(&e.id);
            self.recent_kills.push_back(name.clone());
            self.kills = self.kills.saturating_add(1);
            self.abilities.add_charge(if e.boss { 30 } else { 5 });
            self.defenses.scrap = self.defenses.scrap.saturating_add(
                self.perks.scrap(if e.boss { 15 } else { 1 })
                    * (1 + u32::from(self.event.kind == EventKind::Salvage)),
            );
            if rand::random::<f32>() < self.perks.recycle_chance() {
                self.magazine = (self.magazine + 1).min(self.capacity);
            }
            use super::economy::Reward;
            let reward = if e.boss {
                Reward::Boss
            } else {
                Reward::Kill {
                    special: e.id != "walker",
                    critical: e.critical_kill,
                }
            };
            let amount = reward.amount() + if e.elite.is_some() { 100 } else { 0 };
            self.cash = self.cash.saturating_add(
                (((1 + u32::from(self.loot.active("double_cash"))) * self.perks.kill_cash(amount))
                    as f32
                    * self.income_multiplier)
                    .round() as u32,
            );
            false
        });
    }

    fn finish_wave(&mut self, catalog: &GameCatalog) {
        self.cash = self.cash.saturating_add(
            ((if self.loot.active("double_cash") {
                1000.
            } else {
                500.
            }) * self.income_multiplier)
                .round() as u32,
        );
        if self.wave.is_multiple_of(3) && self.choices.is_empty() {
            self.choices = self.perks.choices(catalog, rand::random());
        }
        self.wave = self.wave.saturating_add(1);
        let difficulty = self.modifier.adjust(self.level.difficulty());
        self.special = Special::for_wave(self.wave);
        self.event = WaveEvent::for_wave(self.wave, rand::random());
        self.gear.restock(self.wave);
        self.remaining_break_ticks = u32::from(difficulty.break_seconds) * TICKS_PER_SECOND;
        self.scheduler =
            WaveScheduler::new(self.wave, catalog, difficulty, 1).expect("validated survival wave");
    }

    fn tick_acid(&mut self) {
        let damage = self
            .acid
            .iter_mut()
            .map(|acid| acid.tick(&self.environment, self.player))
            .max()
            .unwrap_or(0);
        self.acid.retain(|acid| acid.life_ticks > 0);
        if self.receive(damage, Source::Acid, false) {
            self.statuses.apply(
                Effect::Poison,
                Source::Acid,
                self.abilities.debuff_duration(3 * TICKS_PER_SECOND),
            );
        }
    }
}

fn separate_horde(env: &environment::Environment, enemies: &mut [Enemy], player: [f32; 2]) {
    enemies.sort_unstable_by(|a, b| a.position[0].total_cmp(&b.position[0]));
    for index in 0..enemies.len() {
        let (left, right) = enemies.split_at_mut(index + 1);
        let a = &mut left[index];
        for b in right {
            let delta = displacement(a.position, b.position);
            if delta[0] > a.radius() + 19.0 {
                break;
            }
            let distance = length(delta);
            let overlap = a.radius() + b.radius() - distance;
            if overlap > 0.0 {
                let axis = if distance < 0.001 {
                    [1.0, 0.0]
                } else {
                    delta.map(|v| v / distance)
                };
                move_along(&mut a.position, axis, -overlap * 0.5);
                move_along(&mut b.position, axis, overlap * 0.5);
            }
        }
        let delta = displacement(player, a.position);
        let distance = length(delta);
        let radius = a.radius();
        if distance < PLAYER_RADIUS + radius {
            let axis = if distance < 0.001 {
                [1.0, 0.0]
            } else {
                delta.map(|v| v / distance)
            };
            move_along(&mut a.position, axis, PLAYER_RADIUS + radius - distance);
        }
        limit_position(&mut a.position, radius);
        world::resolve(&mut a.position, radius);
        env.resolve(&mut a.position, radius);
    }
}
