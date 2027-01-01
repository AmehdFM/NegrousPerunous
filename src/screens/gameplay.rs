use super::*;
use crate::game::session::{PlayerCommand, TICKS_PER_SECOND};

const WALK: Vec2 = Vec2::new(135., 414.);
const FIRE: Vec2 = Vec2::new(825., 414.);
fn screen([x, y]: [f32; 2]) -> Vec2 {
    Vec2::new(480. + x, 270. - y)
}

pub(super) fn build_target(arena: &Arena) -> [f32; 2] {
    (Vec2::from(arena.player) + Vec2::from(arena.aim) * 44.).to_array()
}

impl Menu {
    pub(super) fn play(
        &mut self,
        dt: f32,
        fingers: impl Iterator<Item = Vec2>,
        keys: &ButtonInput<KeyCode>,
        cursor: Option<Vec2>,
    ) {
        self.message_seconds = (self.message_seconds - dt).max(0.);
        let arena = self.arena.as_mut().unwrap();
        if (matches!(self.tool, Tool::Perks(_))
            && arena.stations.near(arena.player) != Some(Station::Perks))
            || (matches!(self.tool, Tool::Mutate) && arena.choices.is_empty())
        {
            self.tool = Tool::Field;
        }
        let catalog = self.catalog.as_ref().unwrap();
        if keys.just_pressed(KeyCode::Escape) {
            self.page = Page::Pause;
            self.dirty = true;
            return;
        }
        if keys.just_pressed(KeyCode::Tab) {
            arena.switch_weapon(catalog);
        }
        let axis = |a, b| (keys.pressed(a) as i8 - keys.pressed(b) as i8) as f32;
        let mut movement = Vec2::new(
            axis(KeyCode::KeyD, KeyCode::KeyA),
            axis(KeyCode::KeyS, KeyCode::KeyW),
        );
        let mut aim = Vec2::ZERO;
        if keys.just_pressed(KeyCode::KeyQ) {
            arena.active();
        }
        if keys.just_pressed(KeyCode::KeyE) {
            arena.ultimate();
        }
        let mut reload = keys.pressed(KeyCode::KeyR);
        for point in fingers {
            if point.y < 95. {
                continue;
            }
            if point.y > 460.
                && (210.0..750.0).contains(&point.x)
                && !(375.0..585.0).contains(&point.x)
            {
                continue;
            }
            if point.distance(WALK) < 135. {
                movement = (point - WALK) / 55.;
            } else if point.distance(FIRE) < 130. {
                aim = point - FIRE;
            } else if point.y > 460. && (375.0..585.0).contains(&point.x) {
                reload = true;
            } else {
                aim = point - screen(arena.player);
            }
        }
        if keys.pressed(KeyCode::Space)
            && let Some(target) = cursor
        {
            aim = target - screen(arena.player);
        }
        if self.draft.settings.aim_assist && aim.length() > 2. {
            let dir = aim.normalize();
            if let Some(delta) = arena
                .enemies
                .iter()
                .filter(|e| crate::game::world::clear(arena.player, e.position))
                .map(|e| screen(e.position) - screen(arena.player))
                .filter(|d| d.normalize_or_zero().dot(dir) > 0.95)
                .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
            {
                aim = delta;
            }
        }
        let invert = Vec2::new(1., -1.);
        let input = PlayerCommand {
            movement: (movement.clamp_length_max(1.) * invert).to_array(),
            aim: (aim.normalize_or_zero() * invert).to_array(),
            fire: aim.length() > 2.,
            reload,
        };
        self.elapsed += dt.min(0.2);
        let step = 1. / TICKS_PER_SECOND as f32;
        while self.elapsed >= step && arena.outcome.is_none() {
            let before = (
                arena.total_shots,
                arena.health,
                arena.armor,
                arena.reload_ticks,
                arena.player,
                arena.remaining_break_ticks,
            );
            arena.tick(catalog, input);
            let volume = self.draft.settings.effects_volume;
            let reduced = self.draft.settings.reduced_effects;
            self.atmosphere.step(reduced, before.4 != arena.player);
            if arena.total_shots != before.0 {
                self.sound.play(Cue::Shot, volume);
                if !reduced {
                    self.atmosphere.shot(arena);
                }
            }
            if arena.health < before.1 || arena.armor < before.2 {
                self.atmosphere.hurt();
                self.sound.play(Cue::Hit, volume);
            }
            if arena.reload_ticks > 0 && before.3 == 0 {
                self.sound.play(Cue::Reload, volume);
            }
            if !reduced {
                for &pos in &arena.casualties {
                    self.atmosphere.impact(pos);
                }
            }
            if before.5 > 0 && arena.remaining_break_ticks == 0 {
                self.sound.play(Cue::Wave, volume);
            }
            self.elapsed -= step;
            self.dirty = true;
        }
        if let Some(victory) = arena.outcome {
            self.sound.play(
                if victory { Cue::Victory } else { Cue::Defeat },
                self.draft.settings.effects_volume,
            );
            let result = MatchResult {
                id: format!("{:032x}", rand::random::<u128>()),
                character_id: catalog.characters[self.character].id.clone(),
                weapon_id: arena.weapon.clone(),
                wave: arena.wave,
                kills: arena.kills,
                revives: 0,
                victory,
            };
            self.request(Request::Finish(result), Page::Results);
        }
    }
}
pub(super) fn render(
    c: &mut Canvas,
    art: &art::Art,
    a: &Arena,
    character: usize,
    reduced: bool,
    fx: &atmosphere::Atmosphere,
) {
    c.image(480., 270., 840., 350., art.floor.clone(), -3.);
    defenses::draw(c, &a.defenses);
    defenses::stations(c, a, fx.time, reduced);
    fx.draw(c, art, a, reduced);
    for drop in &a.loot.drops {
        let q = screen(drop.position);
        match &drop.kind {
            crate::game::arena::loot::PickupKind::Ammo => {
                c.rect(q.x, q.y, 20., 16., 0x133e29);
                for dx in [-6., 0., 6.] {
                    c.rect(q.x + dx, q.y, 4., 9., 0x91fb8b);
                    c.rect(q.x + dx, q.y - 5., 2., 2., GOLD);
                }
            }
            crate::game::arena::loot::PickupKind::Powerup(_) => {
                c.rect(q.x, q.y, 16., 16., 0x4f235f);
                c.rect(q.x, q.y, 11., 4., GOLD);
                c.rect(q.x, q.y, 4., 11., GOLD);
            }
        }
    }
    if !a.loot.notice.is_empty() {
        c.text(480., 124., &a.loot.notice, 20., GOLD);
    }
    let p = screen(a.player);
    for acid in &a.acid {
        let center = screen(acid.position);
        let impact = screen(acid.landing);
        let radius = if acid.airborne() { 22. } else { acid.radius };
        for i in 0..12 {
            let edge = impact + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 12.) * radius;
            if acid.airborne() {
                c.rect(edge.x, edge.y, 4., 4., 0xf4ce58);
            } else {
                c.rect(edge.x, edge.y, 8., 6., 0x90ca47);
            }
        }
        if acid.airborne() {
            c.rect(center.x, center.y, 10., 10., 0xb3fe42);
            c.rect(center.x, center.y, 4., 4., 0xf7ffd7);
        } else {
            c.rect(center.x, center.y, 32., 28., 0x679d39);
            c.rect(center.x - 5., center.y + 3., 7., 7., 0xcbfe55);
        }
    }
    for e in &a.enemies {
        let q = screen(e.position);
        let width = e.radius() * 3.6;
        let stride = if reduced {
            0.
        } else {
            (fx.time * 9. + q.x * 0.04).sin().abs() * 2.5
        };
        c.rect(q.x, q.y + width * 0.39, width * 0.57, 4., 0x10171a);
        if let Some(image) = art.enemies.get(&e.id) {
            c.image(
                q.x,
                q.y - stride,
                if q.x < p.x { -width } else { width },
                width,
                image.clone(),
                0.5,
            );
        } else {
            c.rect(q.x, q.y, width, width, 0xbf5750);
        }
        if e.boss {
            c.text(q.x, q.y - width / 2., e.health, 15., GOLD);
        }
    }
    c.image(
        p.x,
        p.y - if fx.walking && !reduced {
            (fx.time * 14.).sin().abs() * 3.
        } else {
            0.
        },
        if a.aim[0] < 0. { -42. } else { 42. },
        42.,
        art.characters[character].clone(),
        1.,
    );
    if a.flash_ticks > 0 && !reduced {
        for i in 0..6 {
            let q = p + Vec2::new(a.aim[0], -a.aim[1]) * (22. + i as f32 * 9.);
            c.rect(q.x, q.y, 8. - i as f32, 6. - i as f32, GOLD);
        }
    }
    c.text(
        118.,
        18.,
        format!("PV {}/{}   +{}", a.health, a.max_health, a.armor),
        17.,
        WHITE,
    );
    c.text(
        334.,
        18.,
        format!("OLEADA {:02}   ·   {} BAJAS", a.wave, a.kills),
        16.,
        GOLD,
    );
    c.text(
        570.,
        18.,
        format!("${}   ·   {} chatarra", a.cash, a.defenses.scrap),
        16.,
        MINT,
    );
    let phase = if a.remaining_break_ticks > 0 {
        format!(
            "Horda en {} s",
            a.remaining_break_ticks.div_ceil(TICKS_PER_SECOND)
        )
    } else {
        format!("{} en zona", a.enemies.len())
    };
    c.text(818., 18., phase, 17., GOLD);
    for (pos, name) in [(WALK, "MOVER"), (FIRE, "DISPARAR")] {
        for i in 0..20 {
            let q = pos + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 20.) * 51.;
            c.rect(q.x, q.y, 5., 5., MINT);
        }
        c.text(pos.x, 492., name, 17., MUTED);
    }
    let current = &a.loadout[a.slot];
    let label = if a.magazine == 0
        && current.reserve == 0
        && !["bat", "knife", "axe", "machete", "chainsaw"].contains(&a.weapon.as_str())
    {
        "CUCHILLO".to_string()
    } else {
        format!(
            "{} +{}  {}/{}",
            a.weapon.to_uppercase().replace('_', " "),
            current.level,
            a.magazine,
            current.reserve
        )
    };
    c.text(
        480.,
        473.,
        &label,
        17f32.min(390. / label.chars().count() as f32),
        WHITE,
    );
    c.text(
        480.,
        508.,
        if a.reload_ticks > 0 {
            "RECARGANDO…"
        } else {
            "RECARGAR"
        },
        17.,
        MINT,
    );
}
