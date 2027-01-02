use super::*;
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub enum PickupKind {
    Ammo,
    Powerup(usize),
}

#[derive(Debug, Clone)]
pub struct Pickup {
    pub position: [f32; 2],
    pub kind: PickupKind,
    ttl: u32,
}
#[derive(Debug, Clone, Default)]
pub struct Loot {
    pub drops: Vec<Pickup>,
    pub timers: BTreeMap<String, u32>,
    pub notice: String,
    notice_ticks: u32,
}
impl Loot {
    pub(crate) fn announce(&mut self, message: String) {
        self.notice = message;
        self.notice_ticks = 2 * TICKS_PER_SECOND;
    }
    pub fn active(&self, id: &str) -> bool {
        self.timers.contains_key(id)
    }
    pub(super) fn roll(&mut self, position: [f32; 2], count: usize) {
        let chance = rand::random::<f32>();
        let kind = if chance < 0.045 && count > 0 {
            PickupKind::Powerup(rand::random_range(0..count))
        } else if chance < 0.145 {
            PickupKind::Ammo
        } else {
            return;
        };
        self.drops.push(Pickup {
            position,
            kind,
            ttl: 20 * TICKS_PER_SECOND,
        });
    }
}
impl Arena {
    pub(super) fn tick_loot(&mut self, catalog: &GameCatalog) {
        self.loot.timers.retain(|_, time| {
            *time -= 1;
            *time > 0
        });
        self.loot.notice_ticks = self.loot.notice_ticks.saturating_sub(1);
        if self.loot.notice_ticks == 0 {
            self.loot.notice.clear();
        }
        let mut picked = Vec::new();
        if self.loot.drops.is_empty() {
            return;
        }
        let capacity = self.reserve_capacity(catalog);
        let current = &mut self.loadout[self.slot];
        self.loot.drops.retain_mut(|drop| {
            drop.ttl -= 1;
            if length(displacement(self.player, drop.position)) < 26. {
                if matches!(drop.kind, PickupKind::Ammo) {
                    if current.reserve >= capacity {
                        return drop.ttl > 0;
                    }
                    current.reserve = current.reserve.saturating_add(self.capacity).min(capacity);
                }
                picked.push(drop.kind.clone());
                false
            } else {
                drop.ttl > 0
            }
        });
        for kind in picked {
            let PickupKind::Powerup(i) = kind else {
                self.loot.notice = "Munición".into();
                self.loot.notice_ticks = 2 * TICKS_PER_SECOND;
                continue;
            };
            let item = &catalog.powerups[i];
            let id = &item.effect.id;
            self.loot.notice = item.effect.name.clone();
            self.loot.notice_ticks = 2 * TICKS_PER_SECOND;
            if item.duration_s > 0 {
                self.loot
                    .timers
                    .insert(id.clone(), item.duration_s as u32 * TICKS_PER_SECOND);
            }
            match id.as_str() {
                "max_ammo" | "overload" => {
                    for w in &mut self.loadout {
                        if let Some(gun) = catalog.weapons.iter().find(|gun| gun.id == w.weapon_id)
                        {
                            let base =
                                crate::game::economy::leveled_magazine(gun.magazine, w.level);
                            w.magazine = self.perks.magazine(base);
                            w.reserve = self.perks.reserve(base.saturating_mul(9));
                        }
                    }
                    self.magazine = self.capacity;
                    self.reload_ticks = 0;
                }
                "heal" => {
                    self.health = self.max_health;
                    self.statuses.clear();
                }
                "freeze" => {
                    for enemy in &mut self.enemies {
                        enemy.afflict(Effect::Freeze, Source::Pickup, 2 * TICKS_PER_SECOND);
                    }
                }
                "purge" => {
                    for enemy in &mut self.enemies {
                        if !enemy.boss {
                            enemy.inflict(enemy.health, Source::Pickup);
                        }
                    }
                }
                "reconstruction" => self.defenses.repair_all(),
                "invulnerability" => {
                    self.invulnerability_ticks = item.duration_s as u32 * TICKS_PER_SECOND
                }
                _ => (),
            }
        }
    }
}
