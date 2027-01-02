use super::*;
use crate::game::construction::Defenses;

#[derive(Clone, Debug)]
struct Sound {
    position: [f32; 2],
    radius: f32,
    ticks: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Noise {
    sounds: Vec<Sound>,
}

impl Noise {
    pub fn emit(&mut self, position: [f32; 2], radius: f32) {
        self.sounds.retain(|sound| {
            length(displacement(sound.position, position)) > 12. || sound.radius > radius
        });
        if self.sounds.len() >= 4 {
            self.sounds.remove(0);
        }
        self.sounds.push(Sound {
            position,
            radius,
            ticks: 2 * TICKS_PER_SECOND,
        });
    }

    fn decay(&mut self) {
        self.sounds.retain_mut(|sound| {
            sound.ticks -= 1;
            sound.ticks > 0
        });
    }
}

enum Goal {
    Player,
    Structure([f32; 2], f32),
    Investigate([f32; 2]),
}

impl Enemy {
    fn reachable(
        &self,
        env: &environment::Environment,
        point: [f32; 2],
        distance: f32,
        stop: f32,
    ) -> bool {
        if distance <= stop {
            return env.clear(self.position, point);
        }
        let direction = displacement(self.position, point).map(|axis| axis / distance);
        let travel = distance - stop;
        env.ray_distance(self.position, direction, travel, self.radius()) >= travel
    }

    fn choose_goal(
        &mut self,
        env: &environment::Environment,
        distance: f32,
        defenses: &Defenses,
        noise: &Noise,
    ) -> Goal {
        self.investigation_delay = self.investigation_delay.saturating_sub(1);
        if self.boss || distance <= 96. || self.warning.is_some() || self.id == "spitter" {
            return Goal::Player;
        }
        let siege = self.id == "colossus";
        let mut goal = Goal::Player;
        let mut threat = 96. / distance;
        for sound in noise.sounds.iter().rev() {
            if self.investigation_delay > 0 {
                break;
            }
            let range = length(displacement(self.position, sound.position));
            if range <= 12.01 {
                self.investigation_delay = sound.ticks;
                break;
            }
            if range >= sound.radius {
                continue;
            }
            let score =
                (1. - range / sound.radius) * sound.ticks as f32 / (2 * TICKS_PER_SECOND) as f32;
            if score > threat && self.reachable(env, sound.position, range, 12.) {
                threat = score;
                goal = Goal::Investigate(sound.position);
            }
        }
        let reach = if siege { 260. } else { 135. };
        for structure in &defenses.structures {
            if structure.health == 0
                || matches!(structure.id.as_str(), "electric_trap" | "mechanical_trap")
            {
                continue;
            }
            let range = length(displacement(self.position, structure.position));
            if range > reach {
                continue;
            }
            let score = 1. - range / reach
                + if siege {
                    1.
                } else if structure.id == "turret" {
                    0.4
                } else {
                    0.15
                };
            let stop = self.radius() + structure.radius();
            if score > threat && self.reachable(env, structure.position, range, stop) {
                threat = score;
                goal = Goal::Structure(structure.position, stop);
            }
        }
        goal
    }
}

fn rally(env: &environment::Environment, enemies: &mut [Enemy]) {
    for enemy in enemies.iter_mut() {
        enemy.supported = false;
    }
    for index in 0..enemies.len() {
        let leader = &enemies[index];
        if leader.id != "armored" || leader.health == 0 || leader.statuses.disabled() {
            continue;
        }
        let origin = leader.position;
        for ally in enemies.iter_mut() {
            if !ally.supported
                && ally.id != "armored"
                && !ally.boss
                && length(displacement(origin, ally.position)) <= 110.
                && env.clear(origin, ally.position)
            {
                ally.supported = true;
            }
        }
    }
}

impl Arena {
    pub(super) fn move_enemies(&mut self) {
        rally(&self.environment, &mut self.enemies);
        let mut pending = None;
        for enemy in &mut self.enemies {
            enemy.investigating = false;
            enemy.targeting_structure = false;
            if enemy.statuses.disabled() {
                continue;
            }
            let delta = displacement(enemy.position, self.player);
            let distance = length(delta);
            let speed = self.environment.speed(enemy.position)
                * enemy.speed_at(self.tick_number)
                * enemy.statuses.speed()
                * if enemy.supported { 1.15 } else { 1. }
                * if self.loot.active("freeze") { 0.25 } else { 1. }
                / TICKS_PER_SECOND as f32;
            let goal = enemy.choose_goal(&self.environment, distance, &self.defenses, &self.noise);
            enemy.targeting_structure = matches!(goal, Goal::Structure(..));
            enemy.investigating = matches!(goal, Goal::Investigate(..));
            let (waypoint, contact) = match goal {
                Goal::Player => (self.player, PLAYER_RADIUS + enemy.radius()),
                Goal::Structure(point, stop) => (point, stop),
                Goal::Investigate(point) => (point, 12.),
            };
            if !matches!(goal, Goal::Player) {
                let delta = displacement(enemy.position, waypoint);
                let range = length(delta);
                if range > contact {
                    move_along(
                        &mut enemy.position,
                        delta,
                        speed.min(range - contact) / range,
                    );
                }
                continue;
            }
            let special =
                enemy.special(self.player, distance, &self.environment, &mut self.defenses);
            if special == Some(0) {
                continue;
            }
            if special.is_none()
                && matches!(enemy.id.as_str(), "spitter" | "abomination")
                && self.environment.clear(enemy.position, self.player)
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
                let step = speed.min(distance - contact);
                let waypoint = enemy
                    .flank_target(&self.environment, self.player, distance)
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
            } else if self.invulnerability_ticks == 0
                && pending.is_none()
                && rand::random::<f32>() >= self.perks.dodge_chance()
            {
                let effect = match enemy.id.as_str() {
                    "crawler" => Some(Effect::Slow),
                    "stalker" => Some(Effect::Bleed),
                    "explosive" => Some(Effect::Burn),
                    _ => None,
                };
                pending = Some((enemy.position, special.unwrap_or(enemy.damage), effect));
            }
        }
        self.noise.decay();
        if let Some((position, amount, effect)) = pending
            && self.receive(amount, Source::Claw, false)
        {
            self.last_damage_position = Some(position);
            if let Some(effect) = effect {
                self.statuses.apply(
                    effect,
                    Source::Claw,
                    self.abilities.debuff_duration(3 * TICKS_PER_SECOND),
                );
            }
        }
        separate_horde(&self.environment, &mut self.enemies, self.player);
    }
}
