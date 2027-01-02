use super::*;

impl Enemy {
    pub fn afflict(&mut self, effect: Effect, source: Source, ticks: u32) {
        if self.health == 0
            || (self.boss && matches!(effect, Effect::Freeze | Effect::Stun))
            || (self.id == "spitter" && effect == Effect::Poison)
            || (self.id == "armored" && effect == Effect::Bleed)
        {
            return;
        }
        self.statuses.apply(effect, source, ticks);
    }

    pub(crate) fn inflict(&mut self, amount: u32, source: Source) -> u32 {
        if self.health == 0 || amount == 0 {
            return 0;
        }
        let dealt = amount.min(self.health);
        self.health -= dealt;
        self.last_damage = Some(source);
        if self.health == 0 {
            self.statuses.clear();
        }
        dealt
    }
}

impl Arena {
    pub(super) fn receive(&mut self, amount: u32, source: Source, periodic: bool) -> bool {
        if self.health == 0 || amount == 0 || self.invulnerability_ticks > 0 {
            return false;
        }
        let damage = if self.abilities.running(SkillAction::Fury) {
            amount.div_ceil(2)
        } else {
            amount
        };
        let damage = self
            .perks
            .incoming(damage, self.health <= self.max_health / 3);
        if damage > 0 && self.remaining_break_ticks == 0 && self.event.interrupt_challenge() {
            self.loot.announce("Desafío fallido".into());
        }
        let absorbed = self.armor.min(damage);
        self.armor -= absorbed;
        self.health = self.health.saturating_sub(damage - absorbed);
        self.last_damage_position = None;
        self.last_damage = Some(source);
        if !periodic {
            self.invulnerability_ticks = TICKS_PER_SECOND / 2;
        }
        true
    }

    pub(super) fn tick_statuses(&mut self) {
        for (source, amount) in self.statuses.tick() {
            self.receive(amount, source, true);
        }
        for enemy in &mut self.enemies {
            for (source, amount) in enemy.statuses.tick() {
                let dealt = enemy.inflict(amount, source);
                if dealt > 0 {
                    ballistics::record(&mut self.impacts, enemy.position, dealt, false);
                }
            }
        }
    }

    pub(super) fn resolve_health(&mut self) {
        if self.health > 0 {
            return;
        }
        self.statuses.clear();
        if self.perks.consume_second_chance() {
            self.health = self.max_health.div_ceil(2);
            self.invulnerability_ticks = TICKS_PER_SECOND * 3;
        } else {
            self.summons.clear();
            self.outcome = Some(false);
        }
    }
}
