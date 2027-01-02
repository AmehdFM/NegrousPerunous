use super::*;
use crate::game::{
    session::PlayerId,
    status::{Effect, Source},
};

#[derive(Clone, Debug)]
pub struct Summon {
    pub owner: PlayerId,
    pub action: SkillAction,
    pub position: [f32; 2],
    pub target: Option<[f32; 2]>,
}

impl Summon {
    fn shoot(
        &mut self,
        env: &environment::Environment,
        enemies: &mut [Enemy],
        impacts: &mut Vec<Impact>,
    ) {
        let distance = |enemy: &Enemy| length(displacement(self.position, enemy.position));
        if let Some(enemy) = enemies
            .iter_mut()
            .filter(|enemy| {
                enemy.health > 0
                    && distance(enemy) <= 300.
                    && env.clear(self.position, enemy.position)
            })
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
        {
            self.target = Some(enemy.position);
            let dealt = enemy.inflict(65, Source::Skill);
            ballistics::record(impacts, enemy.position, dealt, false);
        }
    }
}

impl Arena {
    pub(super) fn perform(&mut self, action: SkillAction) {
        match action {
            SkillAction::InstantReload | SkillAction::InfiniteAmmo => {
                self.magazine = self.capacity;
                self.reload_ticks = 0;
            }
            SkillAction::AreaHeal => {
                self.statuses.clear();
                self.health = self.max_health.min(self.health.saturating_add(50));
            }
            SkillAction::MassRevive => {
                self.statuses.clear();
                self.health = self.max_health;
                self.invulnerability_ticks = self.invulnerability_ticks.max(2 * TICKS_PER_SECOND);
            }
            SkillAction::Dash => {
                for _ in 0..25 {
                    move_along(&mut self.player, self.aim, 5.);
                    limit_position(&mut self.player, PLAYER_RADIUS);
                    self.defenses.resolve_player(&mut self.player);
                    world::resolve(&mut self.player, PLAYER_RADIUS);
                    self.environment.resolve(&mut self.player, PLAYER_RADIUS);
                }
                self.invulnerability_ticks = self.invulnerability_ticks.max(TICKS_PER_SECOND / 2);
                self.area_damage(
                    self.player,
                    65.0,
                    120,
                    &[(Effect::Stun, TICKS_PER_SECOND / 2)],
                );
            }
            SkillAction::ChemicalGrenade => {
                let mut center = self.player;
                let distance = self.environment.ray_distance(center, self.aim, 130., 1.);
                move_along(&mut center, self.aim, distance);
                self.area_damage(center, 125., 240, &[(Effect::Poison, 4 * TICKS_PER_SECOND)]);
            }
            SkillAction::AutoTurret | SkillAction::CombatDrone => {
                self.summons.push(Summon {
                    owner: self.player_id,
                    action,
                    position: self.player,
                    target: None,
                });
            }
            SkillAction::MarkTargets
            | SkillAction::InfectionCloud
            | SkillAction::Fury
            | SkillAction::PiercingShots => {}
        }
    }

    fn area_damage(
        &mut self,
        origin: [f32; 2],
        radius: f32,
        damage: u32,
        effects: &[(Effect, u32)],
    ) {
        for enemy in &mut self.enemies {
            if enemy.health > 0
                && length(displacement(origin, enemy.position)) <= radius
                && self.environment.clear(origin, enemy.position)
            {
                let dealt = enemy.inflict(damage, Source::Skill);
                ballistics::record(&mut self.impacts, enemy.position, dealt, false);
                if enemy.health > 0 {
                    for &(effect, ticks) in effects {
                        enemy.afflict(effect, Source::Skill, ticks);
                    }
                }
            }
        }
    }

    pub(super) fn tick_skills(&mut self, elapsed: u32) {
        let recovered = self.abilities.tick(elapsed);
        self.abilities
            .advance_cooldown(elapsed * 1000 / self.perks.cooldown_ms(1000).max(1) - elapsed);
        if self.health == 0 {
            return;
        }
        self.health = self.max_health.min(self.health.saturating_add(recovered));
        let pulse = self.tick_number.is_multiple_of(6);
        self.summons
            .retain(|unit| unit.owner == self.player_id && self.abilities.running(unit.action));
        for unit in &mut self.summons {
            if unit.action == SkillAction::CombatDrone {
                unit.position = self.player;
            }
            unit.target = None;
            if pulse {
                unit.shoot(&self.environment, &mut self.enemies, &mut self.impacts);
            }
        }
        if pulse && self.abilities.running(SkillAction::InfectionCloud) {
            self.area_damage(
                self.player,
                130.,
                50,
                &[
                    (Effect::Poison, 2 * TICKS_PER_SECOND),
                    (Effect::Slow, TICKS_PER_SECOND),
                ],
            );
        }
    }
}
