use super::environment;
use super::{Arena, Enemy, TICKS_PER_SECOND, ballistics, displacement, length, move_along, world};
use super::{Effect, Source};

const FRAG_FUSE: u32 = TICKS_PER_SECOND * 3 / 2;
const SHELL_RADIUS: f32 = 2.;
pub const BLAST_TICKS: u32 = 12;

#[derive(Debug, Clone, Default)]
pub struct Ordnance {
    pub rounds: Vec<Round>,
    pub blasts: Vec<Blast>,
}

#[derive(Debug, Clone)]
pub struct Blast {
    pub position: [f32; 2],
    pub radius: f32,
    pub age: u32,
}

#[derive(Debug, Clone)]
pub struct Round {
    pub position: [f32; 2],
    pub height: f32,
    pub frag: bool,
    velocity: [f32; 2],
    lift: f32,
    ticks: u32,
    remaining: f32,
    radius: f32,
    damage: u32,
    critical: bool,
}

impl Round {
    fn grenade(arena: &Arena) -> Self {
        Self {
            position: arena.player,
            height: 9.,
            frag: true,
            velocity: arena.aim.map(|v| v * 238.),
            lift: 146.,
            ticks: FRAG_FUSE,
            remaining: 0.,
            radius: 104.,
            damage: if arena.perks.has("demolitionist") {
                450
            } else {
                300
            },
            critical: false,
        }
    }

    fn advance_grenade(&mut self, env: &environment::Environment) -> bool {
        let dt = 1. / TICKS_PER_SECOND as f32;
        for axis in 0..2 {
            let mut next = self.position;
            next[axis] += self.velocity[axis] * dt;
            if world::fits(next, SHELL_RADIUS) && !env.blocked(next, SHELL_RADIUS) {
                self.position = next;
            } else {
                self.velocity[axis] *= -0.55;
            }
        }
        self.lift -= 380. * dt;
        self.height += self.lift * dt;
        if self.height <= 0. {
            self.height = 0.;
            self.lift *= -0.36;
            self.velocity = self.velocity.map(|v| v * 0.65);
        }
        self.ticks -= 1;
        self.ticks == 0
    }

    fn advance_shell(&mut self, env: &environment::Environment, enemies: &[Enemy]) -> bool {
        let speed = length(self.velocity);
        let direction = self.velocity.map(|v| v / speed);
        let step = (speed / TICKS_PER_SECOND as f32).min(self.remaining);
        let mut travel = env.ray_distance(self.position, direction, step, SHELL_RADIUS);
        for enemy in enemies.iter().filter(|e| e.health > 0) {
            let [x, y] = displacement(self.position, enemy.position);
            let [dx, dy] = direction;
            let along = x * dx + y * dy;
            let across = x * dy - y * dx;
            let chord = (enemy.radius() + SHELL_RADIUS).powi(2) - across * across;
            if chord >= 0. {
                let half = chord.sqrt();
                if along + half >= 0. {
                    travel = travel.min((along - half).max(0.));
                }
            }
        }
        move_along(&mut self.position, direction, travel);
        self.remaining -= travel;
        travel < step || self.remaining <= 0.
    }

    fn push(
        &self,
        env: &environment::Environment,
        enemy: &mut Enemy,
        delta: [f32; 2],
        strength: f32,
    ) {
        let distance = length(delta);
        if distance < 0.01 || enemy.health == 0 {
            return;
        }
        let direction = delta.map(|v| v / distance);
        let impulse = if enemy.boss { 6. } else { 32. };
        let travel = env.ray_distance(
            enemy.position,
            direction,
            impulse * strength,
            enemy.radius(),
        );
        move_along(&mut enemy.position, direction, travel);
    }
}

impl Arena {
    pub fn frag_path(&self) -> Vec<[f32; 2]> {
        let mut grenade = Round::grenade(self);
        let mut path = vec![grenade.position];
        while !grenade.advance_grenade(&self.environment) {
            if grenade.ticks.is_multiple_of(3) {
                path.push(grenade.position);
            }
        }
        path.push(grenade.position);
        path
    }

    pub(crate) fn throw_frag(&mut self) {
        self.ordnance.rounds.push(Round::grenade(self));
    }

    pub(super) fn launch_round(
        &mut self,
        direction: [f32; 2],
        speed: f32,
        radius: f32,
        range: f32,
        damage: u32,
        critical: bool,
    ) {
        if !speed.is_finite() || speed <= 0. || !range.is_finite() || range <= 0. || radius <= 0. {
            return;
        }
        self.ordnance.rounds.push(Round {
            position: self.player,
            height: 5.,
            frag: false,
            velocity: direction.map(|v| v * speed),
            lift: 0.,
            ticks: 0,
            remaining: range,
            radius,
            damage,
            critical,
        });
    }

    pub(super) fn tick_ordnance(&mut self) {
        self.ordnance.blasts.retain_mut(|blast| {
            blast.age += 1;
            blast.age < BLAST_TICKS
        });
        let mut healed = 0u32;
        self.ordnance.rounds.retain_mut(|round| {
            let detonated = if round.frag {
                round.advance_grenade(&self.environment)
            } else {
                round.advance_shell(&self.environment, &self.enemies)
            };
            if !detonated {
                return true;
            }
            self.ordnance.blasts.push(Blast {
                position: round.position,
                radius: round.radius,
                age: 0,
            });
            for enemy in self.enemies.iter_mut().filter(|e| e.health > 0) {
                let delta = displacement(round.position, enemy.position);
                let distance = (length(delta) - enemy.radius()).max(0.);
                if distance >= round.radius
                    || !self.environment.clear(round.position, enemy.position)
                {
                    continue;
                }
                let strength = 1. - distance / round.radius;
                let amount = (round.damage as f32 * strength).round() as u32;
                let dealt = if !enemy.boss && self.loot.active("extermination") {
                    enemy.health
                } else {
                    amount.min(enemy.health)
                };
                enemy.inflict(dealt, Source::Blast);
                if strength > 0.5 {
                    enemy.afflict(Effect::Burn, Source::Blast, 3 * TICKS_PER_SECOND);
                }
                enemy.critical_kill = round.critical && enemy.health == 0;
                ballistics::record(&mut self.impacts, enemy.position, dealt, round.critical);
                healed = healed.saturating_add(self.perks.leech(dealt));
                round.push(&self.environment, enemy, delta, strength);
            }
            false
        });
        self.health = self.health.saturating_add(healed).min(self.max_health);
    }
}
