use super::*;
use crate::game::{
    economy::*,
    models::{Inventory, ProjectileDefinition, WeaponInstance},
};

impl Arena {
    pub fn prepare(&mut self) {
        self.remaining_break_ticks = 45 * TICKS_PER_SECOND;
    }
    pub fn resume(&mut self) {
        if self.choices.is_empty() {
            self.remaining_break_ticks = 0;
        }
    }
    pub fn select_mutation(&mut self, catalog: &GameCatalog, index: usize) {
        if let Some(id) = self.choices.get(index).cloned() {
            self.choices.clear();
            self.add_perk(catalog, id);
        }
    }
    fn add_perk(&mut self, catalog: &GameCatalog, id: String) {
        self.perks.ids.push(id);
        self.max_health = self.perks.max_health(self.base_health);
        self.health = self.max_health;
        self.armor = self.perks.armor(30);
        self.supply(catalog);
    }
    pub(super) fn supply(&mut self, catalog: &GameCatalog) {
        for w in &mut self.loadout {
            let gun = catalog
                .weapons
                .iter()
                .find(|g| g.id == w.weapon_id)
                .unwrap();
            w.magazine = self.perks.magazine(gun.magazine);
            w.reserve = self.perks.reserve(gun.magazine.saturating_mul(9));
        }
        self.refill(catalog);
    }
    pub fn refill(&mut self, catalog: &GameCatalog) {
        let current = &self.loadout[self.slot];
        let gun = catalog
            .weapons
            .iter()
            .find(|w| w.id == current.weapon_id)
            .unwrap();
        self.weapon.clone_from(&gun.id);
        self.capacity = self.perks.magazine(gun.magazine);
        self.magazine = self.capacity;
        self.reload_ticks = 0;
        self.fire_ticks = 0;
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
    fn equip(&mut self, catalog: &GameCatalog, item: WeaponInstance) {
        self.loadout[self.slot].magazine = self.magazine;
        if let Some(i) = self
            .loadout
            .iter()
            .position(|w| w.weapon_id == item.weapon_id)
        {
            self.slot = i;
        } else if self.loadout.len() < 2 + usize::from(self.perks.has("third_arm")) {
            self.slot = self.loadout.len();
            self.loadout.push(item.clone());
        }
        self.loadout[self.slot] = item;
        self.supply(catalog);
    }
    pub fn trade(
        &mut self,
        catalog: &GameCatalog,
        category: usize,
        index: usize,
    ) -> Result<String, TradeError> {
        if self.remaining_break_ticks == 0 || !self.choices.is_empty() {
            return Err(TradeError::Unavailable);
        }
        let mut wallet = Wallet { cash: self.cash };
        let mut inventory = Inventory::default();
        let msg = match category {
            0 => {
                let gun = catalog.weapons.get(index).ok_or(TradeError::Unavailable)?;
                if self.loadout.iter().any(|w| w.weapon_id == gun.id) {
                    return Err(TradeError::Duplicate);
                }
                buy_weapon(catalog, &mut wallet, &mut inventory, &gun.id)?;
                self.equip(
                    catalog,
                    inventory
                        .firearms
                        .pop()
                        .or(inventory.melee)
                        .ok_or(TradeError::Unavailable)?,
                );
                format!("Equipada · {}", gun.name)
            }
            1 => {
                let upgrade = catalog.upgrades.get(index).ok_or(TradeError::Unavailable)?;
                inventory.items = self.perks.ids.iter().map(|id| (id.clone(), 1)).collect();
                buy_upgrade(catalog, &mut wallet, &mut inventory, &upgrade.effect.id)?;
                self.add_perk(catalog, upgrade.effect.id.clone());
                upgrade.effect.description.clone()
            }
            2 => {
                let prize = spin(
                    catalog,
                    &mut wallet,
                    self.loot.active("clearance"),
                    &mut rand::rng(),
                )?;
                let label = catalog
                    .rarities
                    .iter()
                    .find(|r| r.id == prize.rarity_id)
                    .unwrap();
                let gun = catalog
                    .weapons
                    .iter()
                    .find(|w| w.id == prize.weapon_id)
                    .unwrap();
                let name = format!("Ruleta · {} · {}", gun.name, label.name);
                self.equip(catalog, prize);
                name
            }
            _ => return Err(TradeError::Unavailable),
        };
        self.cash = wallet.cash;
        Ok(msg)
    }

    pub(super) fn weapon_stats(&self, catalog: &GameCatalog) -> WeaponDefinition {
        let mut gun = catalog
            .weapons
            .iter()
            .find(|g| g.id == self.weapon)
            .unwrap()
            .clone();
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
