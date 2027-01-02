use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Elite {
    Swift,
    Armored,
    Brutal,
}

impl Elite {
    pub fn label(self) -> &'static str {
        match self {
            Self::Swift => "Veloz",
            Self::Armored => "Blindado",
            Self::Brutal => "Brutal",
        }
    }

    pub fn color(self) -> u32 {
        match self {
            Self::Swift => 0x8bfff9,
            Self::Armored => 0xfcc45d,
            Self::Brutal => 0xff79bb,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Warning {
    pub center: [f32; 2],
    pub radius: f32,
    pub ticks: u32,
}

#[derive(Debug, Clone)]
pub struct Enemy {
    pub spawn_tick: u32,
    pub position: [f32; 2],
    pub boss: bool,
    pub health: u32,
    pub id: String,
    pub elite: Option<Elite>,
    pub warning: Option<Warning>,
    pub statuses: Statuses,
    pub last_damage: Option<Source>,
    pub critical_kill: bool,
    pub supported: bool,
    pub targeting_structure: bool,
    pub investigating: bool,
    pub(super) investigation_delay: u32,
    pub(crate) damage: u32,
    speed: f32,
    pub(crate) maximum_health: u32,
    pub(super) spit_delay: u32,
    cooldown: u32,
    flank: f32,
}

impl Enemy {
    pub(super) fn spawn(template: Spawn, position: [f32; 2], wave: u32, side: usize) -> Self {
        let mut enemy = Self {
            spawn_tick: 0,
            position,
            boss: template.boss,
            health: template.health,
            id: template.id,
            damage: template.damage,
            speed: template.speed,
            maximum_health: template.health,
            spit_delay: TICKS_PER_SECOND,
            elite: None,
            statuses: Statuses::default(),
            last_damage: None,
            critical_kill: false,
            supported: false,
            targeting_structure: false,
            investigating: false,
            investigation_delay: 0,
            warning: None,
            cooldown: 0,
            flank: if side.is_multiple_of(2) { 1. } else { -1. },
        };
        if wave >= 4 && !enemy.boss && rand::random_range(0..100u32) < wave.min(14) + 1 {
            let elite = match rand::random_range(0..3) {
                0 => Elite::Swift,
                1 => Elite::Armored,
                _ => Elite::Brutal,
            };
            match elite {
                Elite::Swift => enemy.speed *= 1.3,
                Elite::Armored => {
                    enemy.health = enemy.health.saturating_mul(2);
                    enemy.maximum_health = enemy.health;
                }
                Elite::Brutal => {
                    enemy.damage = enemy.damage.saturating_add(enemy.damage.div_ceil(2))
                }
            }
            enemy.elite = Some(elite);
        }
        enemy
    }

    pub fn radius(&self) -> f32 {
        if self.boss {
            19.0
        } else if self.id == "colossus" {
            14.0
        } else {
            9.0
        }
    }

    pub fn phase(&self) -> u8 {
        let health = u64::from(self.health);
        let max = u64::from(self.maximum_health);
        match self.id.as_str() {
            "executioner" if health * 5 <= max * 2 => 2,
            "abomination" if health * 3 <= max => 3,
            "abomination" if health * 3 <= max * 2 => 2,
            _ => 1,
        }
    }

    pub(super) fn speed_at(&self, tick: u32) -> f32 {
        self.speed
            * match (self.id.as_str(), self.phase()) {
                ("executioner", 2) => 1.7,
                ("runner", _) if tick % 75 > 45 => 0.55,
                ("abomination", 2) => 1.4,
                ("abomination", 3) => 1.9,
                _ => 1.0,
            }
    }

    pub(super) fn flank_target(
        &self,
        env: &environment::Environment,
        player: [f32; 2],
        distance: f32,
    ) -> Option<[f32; 2]> {
        if !(90.0..260.0).contains(&distance) || !matches!(self.id.as_str(), "stalker" | "runner") {
            return None;
        }
        let [dx, dy] = displacement(self.position, player);
        let offset = self.flank * (distance - 90.).min(75.) / distance;
        let target = [player[0] - offset * dy, player[1] + offset * dx];
        (target[0].abs() < HALF_WIDTH - self.radius()
            && target[1].abs() < HALF_HEIGHT - self.radius()
            && world::fits(target, self.radius())
            && env.clear(self.position, target)
            && env.clear(target, player))
        .then_some(target)
    }

    pub(super) fn special(
        &mut self,
        player: [f32; 2],
        distance: f32,
        env: &environment::Environment,
        defenses: &mut super::super::construction::Defenses,
    ) -> Option<u32> {
        if let Some(mut warning) = self.warning.take() {
            warning.ticks -= 1;
            if warning.ticks > 0 {
                self.warning = Some(warning);
                return Some(0);
            }
            self.cooldown = (5 - u32::from(self.phase())) * TICKS_PER_SECOND;
            match self.id.as_str() {
                "explosive" => self.health = 0,
                "stalker" | "executioner" | "colossus" => {
                    let delta = displacement(self.position, warning.center);
                    let steps = (length(delta) / 6.).ceil().max(1.);
                    let radius = self.radius();
                    for _ in 0..steps as usize {
                        let mut next = self.position;
                        move_along(&mut next, delta, 1. / steps);
                        if !world::fits(next, radius) {
                            break;
                        }
                        if let Some(obstacle) = defenses.structures.iter_mut().find(|s| {
                            s.health > 0
                                && s.id != "electric_trap"
                                && length(displacement(s.position, next)) < radius + s.radius()
                        }) {
                            obstacle.health = obstacle
                                .health
                                .saturating_sub(self.damage.saturating_mul(2));
                            return Some(0);
                        }
                        self.position = next;
                    }
                    if length(displacement(self.position, warning.center)) > radius {
                        return Some(0);
                    }
                }
                _ => (),
            }
            return Some(
                if length(displacement(player, warning.center)) <= warning.radius
                    && env.clear(player, warning.center)
                {
                    self.damage
                } else {
                    0
                },
            );
        }
        self.cooldown = self.cooldown.saturating_sub(1);
        if self.cooldown > 0 {
            return None;
        }
        let (range, radius, ticks) = match self.id.as_str() {
            "explosive" => (40., 65., 24),
            "stalker" => (87., 33., 15),
            "colossus" => (95., 52., 27),
            "executioner" if self.phase() == 2 => (150., 65., 21),
            "executioner" => (125., 55., 28),
            "abomination" => (165., 42. + 10. * self.phase() as f32, 30),
            _ => return None,
        };
        if distance > range || !env.clear(self.position, player) {
            return None;
        }
        self.warning = Some(Warning {
            center: if self.id == "explosive" {
                self.position
            } else {
                player
            },
            radius,
            ticks,
        });
        Some(0)
    }
}
