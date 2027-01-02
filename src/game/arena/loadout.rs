use super::*;
use crate::game::{
    economy::{apply_level, leveled_magazine},
    models::{ProjectileDefinition, WeaponInstance},
};

impl Arena {
    pub fn select_mutation(&mut self, catalog: &GameCatalog, index: usize) {
        if let Some(id) = self.choices.get(index).cloned() {
            self.choices.clear();
            self.add_perk(catalog, id);
        }
    }
    pub(crate) fn add_perk(&mut self, catalog: &GameCatalog, id: String) {
        let old_health = self.max_health;
        let old_armor = self.perks.armor(100);
        self.perks.ids.push(id);
        self.max_health = self.perks.max_health(self.base_health);
        self.health = self
            .health
            .saturating_add(self.max_health.saturating_sub(old_health))
            .min(self.max_health);
        self.armor += self.perks.armor(100).saturating_sub(old_armor);
        let current = &self.loadout[self.slot];
        let gun = catalog
            .weapons
            .iter()
            .find(|g| g.id == current.weapon_id)
            .unwrap();
        self.capacity = self
            .perks
            .magazine(leveled_magazine(gun.magazine, current.level));
    }
    pub fn refill(&mut self, catalog: &GameCatalog) {
        let current = &self.loadout[self.slot];
        let gun = catalog
            .weapons
            .iter()
            .find(|w| w.id == current.weapon_id)
            .unwrap();
        self.weapon.clone_from(&gun.id);
        self.capacity = self
            .perks
            .magazine(leveled_magazine(gun.magazine, current.level));
        self.magazine = self.capacity;
        self.reload_ticks = 0;
        self.fire_ticks = 0;
        self.recoil = 0.;
    }
    pub fn switch_weapon(&mut self, catalog: &GameCatalog) {
        if self.loadout.len() < 2 {
            return;
        }
        self.loadout[self.slot].magazine = self.magazine;
        self.slot = (self.slot + 1) % self.loadout.len();
        self.refill(catalog);
        self.magazine = self.loadout[self.slot].magazine.min(self.capacity);
    }
    pub(crate) fn equip(&mut self, catalog: &GameCatalog, item: WeaponInstance) {
        self.loadout[self.slot].magazine = self.magazine;
        if self.loadout.len() < self.perks.firearm_slots() {
            self.slot = self.loadout.len();
            self.loadout.push(item);
        } else {
            self.loadout[self.slot] = item;
        }
        self.refill(catalog);
        self.loadout[self.slot].magazine = self.magazine;
    }

    pub(super) fn weapon_stats(&self, catalog: &GameCatalog) -> WeaponDefinition {
        let mut gun = catalog
            .weapons
            .iter()
            .find(|g| g.id == self.weapon)
            .unwrap()
            .clone();
        apply_level(&mut gun, self.loadout[self.slot].level);
        gun.magazine = self.capacity;
        gun.reload_ms = self.perks.reload_ms(gun.reload_ms);
        gun.rpm = self.perks.rpm(gun.rpm);
        gun.penetration = self.perks.penetration(gun.penetration);
        gun.spread_degrees = self.perks.spread(gun.spread_degrees);
        for m in &self.loadout[self.slot].modifiers {
            match m.effect_id.as_str() {
                "damage" => gun.damage = (gun.damage as f32 * (1. + m.magnitude)).round() as u32,
                "fire_rate" => gun.rpm = (gun.rpm as f32 * (1. + m.magnitude)).round() as u16,
                "accuracy" => gun.spread_degrees *= 1. - m.magnitude,
                "mobility" => gun.mobility *= 1. + m.magnitude,
                _ => (),
            }
        }
        gun
    }
    pub(super) fn melee(gun: &WeaponDefinition) -> bool {
        matches!(gun.projectile, ProjectileDefinition::Contact)
    }
}
