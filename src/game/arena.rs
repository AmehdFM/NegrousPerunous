mod ballistics;
pub mod ordnance;
pub use ballistics::Impact;
mod loadout;
pub mod loot;
use super::{
    abilities::{AbilityKit, SkillAction},
    catalog::GameCatalog,
    models::{Difficulty, WeaponDefinition},
    session::{PlayerCommand, TICKS_PER_SECOND},
    waves::{Spawn, WaveScheduler},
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

    fn tick(&mut self, player: [f32; 2]) -> u32 {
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
            && world::clear(self.position, player)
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
    turret: [f32; 2],
    pub(crate) capacity: u16,
    pub total_shots: u32,
    pub casualties: Vec<[f32; 2]>,
    scheduler: WaveScheduler,
    navigation: world::FlowField,
    tick_number: u32,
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
        let profile = catalog
            .characters
            .get(character)
            .unwrap_or(&catalog.characters[0]);
        let gun = catalog.weapons.iter().find(|g| g.id == "glock_17").unwrap();
        Self {
            player: [0., 0.],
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
            turret: [0.0, 0.0],
            capacity: gun.magazine,
            total_shots: 0,
            casualties: Vec::new(),
            navigation: Default::default(),
            scheduler: WaveScheduler::new(1, catalog, Difficulty::default(), 1)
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

    fn perform(&mut self, action: SkillAction) {
        match action {
            SkillAction::InstantReload | SkillAction::InfiniteAmmo => {
                self.magazine = self.capacity;
                self.reload_ticks = 0;
            }
            SkillAction::AreaHeal => self.health = self.max_health.min(self.health + 50),
            SkillAction::MassRevive => {
                self.health = self.max_health;
                self.invulnerability_ticks = 2 * TICKS_PER_SECOND;
            }
            SkillAction::Dash => {
                for _ in 0..25 {
                    move_along(&mut self.player, self.aim, 5.);
                    limit_position(&mut self.player, PLAYER_RADIUS);
                    self.defenses.resolve_player(&mut self.player);
                    world::resolve(&mut self.player, PLAYER_RADIUS);
                }
                self.invulnerability_ticks = TICKS_PER_SECOND / 2;
                self.area_damage(self.player, 65.0, 120);
            }
            SkillAction::ChemicalGrenade => {
                let mut center = self.player;
                for _ in 0..26 {
                    let mut next = center;
                    move_along(&mut next, self.aim, 5.);
                    if !world::clear(center, next) {
                        break;
                    }
                    center = next;
                }
                limit_position(&mut center, 0.);
                self.area_damage(center, 125., 240);
            }
            SkillAction::AutoTurret => self.turret = self.player,
            SkillAction::CombatDrone
            | SkillAction::MarkTargets
            | SkillAction::InfectionCloud
            | SkillAction::Fury
            | SkillAction::PiercingShots => {}
        }
    }

    fn area_damage(&mut self, origin: [f32; 2], radius: f32, damage: u32) {
        for enemy in &mut self.enemies {
            if length(displacement(origin, enemy.position)) <= radius
                && world::clear(origin, enemy.position)
            {
                enemy.health = enemy.health.saturating_sub(damage);
            }
        }
    }

    fn tick_skills(&mut self, elapsed: u32) {
        let recovered = self.abilities.tick(elapsed);
        self.abilities
            .advance_cooldown(elapsed * 1000 / self.perks.cooldown_ms(1000).max(1) - elapsed);
        self.health = self.max_health.min(self.health + recovered);
        if !self.tick_number.is_multiple_of(6) {
            return;
        }
        if self.abilities.running(SkillAction::InfectionCloud) {
            self.area_damage(self.player, 130., 50)
        }
        for (ability, origin) in [
            (SkillAction::AutoTurret, self.turret),
            (SkillAction::CombatDrone, self.player),
        ] {
            if self.abilities.running(ability)
                && let Some(enemy) = self
                    .enemies
                    .iter_mut()
                    .filter(|e| e.health > 0 && world::clear(origin, e.position))
                    .min_by(|a, b| {
                        length(displacement(origin, a.position))
                            .total_cmp(&length(displacement(origin, b.position)))
                    })
                && length(displacement(origin, enemy.position)) <= 300.0
            {
                enemy.health = enemy.health.saturating_sub(65);
            }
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
        self.tick_number = self.tick_number.wrapping_add(1);
        self.invulnerability_ticks = self.invulnerability_ticks.saturating_sub(1);
        self.flash_ticks = self.flash_ticks.saturating_sub(1);
        let movement = length(input.movement);
        if movement.is_finite() && movement > 0.0 {
            move_along(
                &mut self.player,
                input.movement,
                self.perks.speed(PLAYER_SPEED) * gun.mobility
                    / TICKS_PER_SECOND as f32
                    / movement.max(1.0),
            );
            limit_position(&mut self.player, PLAYER_RADIUS);
        }
        self.defenses.resolve_player(&mut self.player);
        world::resolve(&mut self.player, PLAYER_RADIUS);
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
        self.fire(&gun, input);
        self.defenses.tick(&mut self.enemies);
        let health_before = self.health;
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
        if self.health == 0 && self.perks.consume_second_chance() {
            self.health = self.max_health.div_ceil(2);
            self.invulnerability_ticks = TICKS_PER_SECOND * 3;
        }
        self.remove_dead(catalog);
        if self.health == 0 {
            self.outcome = Some(false);
        } else if self.remaining_break_ticks == 0 && self.scheduler.complete(self.enemies.len()) {
            self.finish_wave(catalog);
        }
    }

    fn spawn_group(&mut self, elapsed: u32) {
        for spawn in self.scheduler.advance(elapsed, self.enemies.len()) {
            let sector = world::sector_index(self.player);
            let (index, position) = (0..world::DOOR_OFFSETS.len())
                .map(|step| (self.door + step) % world::DOOR_OFFSETS.len())
                .map(|index| (index, world::door(sector, index)))
                .find(|(_, position)| {
                    (150.0..=620.0).contains(&length(displacement(*position, self.player)))
                })
                .expect("every sector has multiple safe entrances");
            self.door = (index + 1) % world::DOOR_OFFSETS.len();
            self.enemies
                .push(Enemy::spawn(spawn, position, self.wave, self.door));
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
            let reach = world::ray_distance(self.player, direction, gun.range, 0.);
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
                        && world::clear(self.player, e.position))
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
            for (_, e) in hits.into_iter().take(count) {
                let low = e.health <= e.maximum_health / 3;
                let base = if low {
                    (damage as f32 * (1. + execute)) as u32
                } else {
                    damage
                };
                let before = e.health;
                let dealt = self.perks.damage(base, gun, critical, low).min(e.health);
                e.health = if self.loot.active("extermination") && !e.boss {
                    0
                } else {
                    e.health - dealt
                };
                e.critical_kill = critical && e.health == 0;
                ballistics::record(&mut self.impacts, e.position, before - e.health, critical);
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
            self.kills = self.kills.saturating_add(1);
            self.abilities.add_charge(if e.boss { 30 } else { 5 });
            self.defenses.scrap = self
                .defenses
                .scrap
                .saturating_add(self.perks.scrap(if e.boss { 15 } else { 1 }));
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
                (1 + u32::from(self.loot.active("double_cash"))) * self.perks.kill_cash(amount),
            );
            false
        });
    }

    fn finish_wave(&mut self, catalog: &GameCatalog) {
        self.cash = self
            .cash
            .saturating_add(if self.loot.active("double_cash") {
                1000
            } else {
                500
            });
        if self.wave.is_multiple_of(3) && self.choices.is_empty() {
            self.choices = self.perks.choices(catalog, rand::random());
        }
        self.wave = self.wave.saturating_add(1);
        let difficulty = Difficulty::default();
        self.gear.restock(self.wave);
        self.remaining_break_ticks = u32::from(difficulty.break_seconds) * TICKS_PER_SECOND;
        self.scheduler =
            WaveScheduler::new(self.wave, catalog, difficulty, 1).expect("validated survival wave");
    }

    fn tick_acid(&mut self) {
        let damage = self
            .acid
            .iter_mut()
            .map(|acid| acid.tick(self.player))
            .max()
            .unwrap_or(0);
        self.acid.retain(|acid| acid.life_ticks > 0);
        if self.invulnerability_ticks == 0 && damage > 0 {
            let reduced = self.abilities.debuff_duration(damage);
            let reduced = self
                .perks
                .incoming(reduced, self.health <= self.max_health / 3);
            let absorbed = reduced.min(self.armor);
            self.armor -= absorbed;
            self.health = self.health.saturating_sub(reduced - absorbed);
            self.invulnerability_ticks = TICKS_PER_SECOND / 2;
        }
    }

    fn move_enemies(&mut self) {
        self.navigation.refresh(self.player);
        for enemy in &mut self.enemies {
            let delta = displacement(enemy.position, self.player);
            let distance = length(delta);
            let contact = PLAYER_RADIUS + enemy.radius();
            let special = enemy.special(self.player, distance, &mut self.defenses);
            if special == Some(0) {
                continue;
            }
            if special.is_none()
                && matches!(enemy.id.as_str(), "spitter" | "abomination")
                && world::clear(enemy.position, self.player)
            {
                enemy.spit_delay = enemy.spit_delay.saturating_sub(1);
                if enemy.spit_delay == 0 && distance < 330.0 {
                    self.acid
                        .push(Acid::launch(enemy.position, self.player, enemy.damage));
                    enemy.spit_delay = TICKS_PER_SECOND
                        * if enemy.boss {
                            4 - u32::from(enemy.phase())
                        } else {
                            4
                        };
                }
                if !enemy.boss && (contact + 0.01..=200.).contains(&distance) {
                    continue;
                }
            }
            if special.is_none() && distance > contact + 0.01 {
                let step = (enemy.speed_at(self.tick_number)
                    * if self.loot.active("freeze") {
                        0.25
                    } else {
                        1.0
                    }
                    / TICKS_PER_SECOND as f32)
                    .min(distance - contact);
                let waypoint = enemy
                    .flank_target(self.player, distance)
                    .unwrap_or_else(|| {
                        self.navigation
                            .waypoint(enemy.position, self.player, enemy.radius())
                    });
                let towards = displacement(enemy.position, waypoint);
                move_along(
                    &mut enemy.position,
                    towards,
                    step / length(towards).max(step),
                );
            } else if self.invulnerability_ticks == 0 {
                let damage = special.unwrap_or(enemy.damage);
                let damage = if self.abilities.running(SkillAction::Fury) {
                    damage.div_ceil(2)
                } else {
                    damage
                };
                let damage = if rand::random::<f32>() < self.perks.dodge_chance() {
                    0
                } else {
                    self.perks
                        .incoming(damage, self.health <= self.max_health / 3)
                };
                let absorbed = damage.min(self.armor);
                self.armor -= absorbed;
                self.health = self.health.saturating_sub(damage - absorbed);
                self.invulnerability_ticks = TICKS_PER_SECOND / 2;
            }
        }
        separate_horde(&mut self.enemies, self.player);
    }
}

fn separate_horde(enemies: &mut [Enemy], player: [f32; 2]) {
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
    }
}
