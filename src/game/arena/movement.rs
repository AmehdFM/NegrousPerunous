use super::*;

#[derive(Debug, Clone)]
pub struct Stamina {
    pub remaining: u32,
    recovery_delay: u32,
    dodge_ticks: u32,
    direction: [f32; 2],
}

impl Default for Stamina {
    fn default() -> Self {
        Self {
            remaining: 120,
            recovery_delay: 0,
            dodge_ticks: 0,
            direction: [0.; 2],
        }
    }
}

impl Arena {
    pub fn dodge(&mut self, movement: [f32; 2]) {
        let stamina = &mut self.stamina;
        if self.outcome.is_some()
            || self.statuses.disabled()
            || stamina.remaining < 40
            || stamina.dodge_ticks > 0
        {
            return;
        }
        let magnitude = length(movement);
        stamina.direction = if magnitude.is_finite() && magnitude > 0.1 {
            movement.map(|v| v / magnitude)
        } else {
            self.aim
        };
        stamina.remaining -= 40;
        stamina.dodge_ticks = 6;
        stamina.recovery_delay = TICKS_PER_SECOND;
        self.invulnerability_ticks = self.invulnerability_ticks.max(5);
    }

    pub(super) fn walk(&mut self, input: PlayerCommand, mobility: f32) {
        let stamina = &mut self.stamina;
        let mut direction = input.movement;
        let magnitude = length(direction);
        if !magnitude.is_finite() {
            return;
        }
        let mut speed = self.perks.speed(PLAYER_SPEED) * mobility;
        if stamina.dodge_ticks > 0 {
            direction = stamina.direction;
            stamina.dodge_ticks -= 1;
            speed = 385.;
        } else if input.sprint
            && magnitude > 0.1
            && stamina.remaining > 0
            && !self.statuses.disabled()
        {
            speed *= 1.5;
            stamina.remaining -= 1;
            stamina.recovery_delay = TICKS_PER_SECOND / 2;
        } else if stamina.recovery_delay > 0 {
            stamina.recovery_delay -= 1;
        } else if !input.sprint || magnitude <= 0.1 {
            stamina.remaining = (stamina.remaining + 1).min(120);
        }
        let distance = self.environment.speed(self.player) * self.statuses.speed() * speed
            / TICKS_PER_SECOND as f32
            / length(direction).max(1.);
        move_along(&mut self.player, direction, distance);
        limit_position(&mut self.player, PLAYER_RADIUS);
        self.defenses.resolve_player(&mut self.player);
        world::resolve(&mut self.player, PLAYER_RADIUS);
        self.environment.resolve(&mut self.player, PLAYER_RADIUS);
    }
}
