use super::{Arena, TICKS_PER_SECOND, WeaponDefinition};
use rand::RngExt;

#[derive(Debug, Clone, Copy)]
pub struct Impact {
    pub position: [f32; 2],
    pub damage: u32,
    pub critical: bool,
    pub age: u32,
}

impl Arena {
    pub(super) fn recover_aim(&mut self) {
        self.traces.clear();
        self.recoil = (self.recoil - 6. / TICKS_PER_SECOND as f32).max(0.);
        self.impacts.retain_mut(|hit| {
            hit.age += 1;
            hit.age < TICKS_PER_SECOND / 2
        });
    }

    pub(super) fn shot_offset(&mut self, gun: &WeaponDefinition) -> f32 {
        self.last_weapon_id.clone_from(&gun.id);
        if Self::melee(gun) {
            return 0.;
        }
        let spread = if gun.pellets > 1 {
            0.
        } else {
            gun.spread_degrees * 0.5
        };
        let angle = rand::rng().random_range(-1.0_f32..=1.) * (spread + self.recoil);
        self.recoil = (self.recoil + self.abilities.recoil(gun.recoil)).min(7.);
        angle.to_radians()
    }
}

pub(super) fn record(hits: &mut Vec<Impact>, position: [f32; 2], damage: u32, critical: bool) {
    if let Some(hit) = hits
        .iter_mut()
        .rev()
        .take_while(|h| h.age == 0)
        .find(|h| h.position == position)
    {
        hit.damage = hit.damage.saturating_add(damage);
        hit.critical |= critical;
    } else {
        if hits.len() >= 32 {
            hits.remove(0);
        }
        hits.push(Impact {
            position,
            damage,
            critical,
            age: 0,
        });
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Trace {
    pub start: [f32; 2],
    pub end: [f32; 2],
    pub wall: bool,
}
