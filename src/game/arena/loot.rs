use super::*;
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct Pickup {
    pub position: [f32; 2],
    pub index: usize,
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
    pub fn active(&self, id: &str) -> bool {
        self.timers.contains_key(id)
    }
    pub(super) fn roll(&mut self, position: [f32; 2], count: usize) {
        if count > 0 && rand::random::<f32>() < 0.045 {
            self.drops.push(Pickup {
                position,
                index: rand::random_range(0..count),
                ttl: 20 * TICKS_PER_SECOND,
            });
        }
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
        self.loot.drops.retain_mut(|drop| {
            drop.ttl -= 1;
            if length(displacement(self.player, drop.position)) < 26. {
                picked.push(drop.index);
                false
            } else {
                drop.ttl > 0
            }
        });
        for i in picked {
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
                            w.magazine = self.perks.magazine(gun.magazine);
                            w.reserve = self.perks.reserve(gun.magazine.saturating_mul(9));
                        }
                    }
                    self.magazine = self.capacity;
                    self.reload_ticks = 0;
                }
                "heal" => self.health = self.max_health,
                "purge" => {
                    for enemy in &mut self.enemies {
                        if !enemy.boss {
                            enemy.health = 0;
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
