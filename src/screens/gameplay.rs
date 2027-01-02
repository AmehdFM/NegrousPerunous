use super::*;
use crate::game::session::{PlayerCommand, TICKS_PER_SECOND};
use crate::game::waves::Special;

#[derive(Default)]
pub(super) struct GamepadHud {
    origins: [Vec2; 2],
    displacement: [Vec2; 2],
    radius: f32,
    frames: u32,
    elapsed: f32,
    fps: u32,
    pub(super) dodge: bool,
}

impl GamepadHud {
    fn reset(&mut self, dt: f32, settings: &PlayerSettings) {
        self.elapsed += dt;
        self.frames += 1;
        if self.elapsed >= 0.5 {
            self.fps = (self.frames as f32 / self.elapsed).round() as u32;
            self.elapsed = 0.;
            self.frames = 0;
        }
        self.radius = 51. * settings.joystick_size as f32 / 100.;
        let inset = 96. + 39. * settings.joystick_position as f32;
        self.origins = [Vec2::new(inset, 414.), Vec2::new(960. - inset, 414.)];
        self.displacement = [Vec2::ZERO; 2];
    }

    pub(super) fn draw(&self, c: &mut Canvas, settings: &PlayerSettings) {
        for (index, name) in ["MOVER", "DISPARAR"].into_iter().enumerate() {
            let pos = self.origins[index];
            for i in 0..20 {
                let q =
                    pos + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 20.) * self.radius;
                c.rect(q.x, q.y, 5., 5., MINT);
            }
            let thumb = pos + self.displacement[index] * self.radius;
            c.rect(thumb.x, thumb.y, 12., 12., MINT);
            if index == 0 {
                c.text(pos.x, pos.y + self.radius + 18., name, 15., MUTED);
            }
        }
        if settings.show_fps && self.fps > 0 {
            c.text(918., 18., format!("{} FPS", self.fps), 14., MINT);
        }
    }
}

pub(super) fn build_target(arena: &Arena) -> [f32; 2] {
    (Vec2::from(arena.player) + Vec2::from(arena.aim) * 44.).to_array()
}

impl Menu {
    pub(super) fn play(
        &mut self,
        dt: f32,
        fingers: impl Iterator<Item = (Vec2, Vec2, bool)>,
        keys: &ButtonInput<KeyCode>,
        cursor: Option<Vec2>,
    ) {
        self.message_seconds = (self.message_seconds - dt).max(0.);
        let quick_action = if keys.just_pressed(KeyCode::KeyG) {
            Some(if matches!(self.tool, Tool::Throw) {
                Action::Use(GearItem::Frag)
            } else {
                Action::Panel(Tool::Throw)
            })
        } else if keys.just_pressed(KeyCode::KeyH) {
            Some(Action::Use(GearItem::Medkit))
        } else if keys.just_pressed(KeyCode::KeyV) {
            Some(Action::Use(GearItem::Plate))
        } else if keys.just_pressed(KeyCode::KeyB) {
            Some(Action::Panel(
                if matches!(self.tool, Tool::Gear | Tool::Throw) {
                    Tool::Field
                } else {
                    Tool::Gear
                },
            ))
        } else {
            None
        };
        if let Some(action) = quick_action {
            self.act(action);
        }
        if keys.just_pressed(KeyCode::KeyQ) {
            self.act(Action::Skill(false));
        }
        if keys.just_pressed(KeyCode::KeyE) {
            self.act(Action::Skill(true));
        }
        let arena = self.arena.as_mut().unwrap();
        let view = View::follow(arena.player);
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
        let mut sprint = keys.pressed(KeyCode::ShiftLeft);
        let mut movement = Vec2::new(
            axis(KeyCode::KeyD, KeyCode::KeyA),
            axis(KeyCode::KeyS, KeyCode::KeyW),
        );
        let mut aim = Vec2::ZERO;

        let mut reload = keys.pressed(KeyCode::KeyR);
        let settings = &self.draft.settings;
        self.gamepad.reset(dt, settings);
        for (start, point, touch) in fingers {
            if self
                .buttons
                .iter()
                .any(|(bounds, _)| bounds.contains(start))
                || start.y < 95.
                || (start.x < 60. && (215.0..275.0).contains(&start.y))
            {
                continue;
            }
            if start.y > 460. && (210.0..750.0).contains(&start.x) {
                if (375.0..585.0).contains(&start.x) {
                    reload = true;
                }
                continue;
            }
            let side = usize::from(start.x > 480.);
            let origin = &mut self.gamepad.origins[side];
            let dynamic = touch && settings.dynamic_joysticks;
            if (dynamic && start.y >= 294. && (start.x - 480.).abs() > 185.)
                || (!dynamic && start.distance(*origin) < self.gamepad.radius + 78.)
            {
                if dynamic {
                    *origin = start;
                }
                let raw = (point - *origin) * (settings.sensitivity as f32 / 100.);
                let stick = (raw / self.gamepad.radius).clamp_length_max(1.);
                self.gamepad.displacement[side] = stick;
                if side == 0 {
                    sprint = raw.length() > self.gamepad.radius * 1.35;
                    movement = stick;
                } else if raw.length() > 5. {
                    aim = raw;
                }
            } else {
                aim = point - view.screen(arena.player);
            }
        }
        if keys.pressed(KeyCode::Space)
            && let Some(target) = cursor
        {
            aim = target - view.screen(arena.player);
        }
        let preview = matches!(self.tool, Tool::Throw | Tool::Build(_));
        if aim.length() <= 2. {
            self.wait_for_aim_release = false;
        }
        if !preview && self.draft.settings.aim_assist && aim.length() > 2. {
            let dir = aim.normalize();
            if let Some(delta) = arena
                .enemies
                .iter()
                .filter(|e| view.visible(e.position, 0.))
                .filter(|e| arena.environment.clear(arena.player, e.position))
                .map(|e| view.screen(e.position) - view.screen(arena.player))
                .filter(|d| d.normalize_or_zero().dot(dir) > 0.95)
                .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
            {
                aim = delta;
            }
        }
        let invert = Vec2::new(1., -1.);
        let input = PlayerCommand {
            sprint,
            movement: (movement.clamp_length_max(1.) * invert).to_array(),
            aim: (aim.normalize_or_zero() * invert).to_array(),
            fire: !preview && !self.wait_for_aim_release && aim.length() > 2.,
            reload,
        };
        if std::mem::take(&mut self.gamepad.dodge) || keys.just_pressed(KeyCode::KeyC) {
            arena.dodge(input.movement);
        }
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
            soundscape::update(
                &self.sound,
                arena,
                &self.draft.settings,
                before.4 != arena.player,
            );
            let quality = self.draft.settings.graphics_quality;
            self.atmosphere.quality(quality);
            let reduced = self.draft.settings.reduced_effects || quality == 0;
            self.atmosphere
                .step(reduced, before.4 != arena.player, arena);
            if arena.total_shots != before.0 {
                self.sound.play(Cue::shot(&arena.last_weapon_id), volume);
                if !reduced {
                    self.atmosphere.shot(arena);
                }
            }
            if arena.health < before.1 || arena.armor < before.2 {
                self.atmosphere.hurt(arena);
                self.sound.play(Cue::Hit, volume);
            }
            if arena.reload_ticks > 0 && before.3 == 0 {
                self.sound.play(Cue::Reload, volume);
            }
            if !reduced {
                for hit in arena.impacts.iter().filter(|h| h.age == 0) {
                    self.atmosphere.impact(hit.position);
                }
                for &pos in &arena.casualties {
                    self.atmosphere.impact(pos);
                }
            }
            if before.5 > 0 && arena.remaining_break_ticks == 0 {
                self.sound.play(
                    if arena.special == Special::Boss {
                        Cue::Boss
                    } else {
                        Cue::Wave
                    },
                    volume,
                );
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
    settings: &PlayerSettings,
    fx: &atmosphere::Atmosphere,
) {
    let reduced = settings.reduced_effects || settings.graphics_quality == 0;
    let view = View::follow(a.player).offset(fx.camera(reduced));
    view.terrain(c, art);
    scenery::draw(c, a, view, reduced);
    defenses::draw(c, &a.defenses, view);
    defenses::stations(c, a, fx.time, reduced, view);
    fx.draw(c, art, a, reduced, view);
    for drop in &a.loot.drops {
        if !view.visible(drop.position, 12.) {
            continue;
        }
        let q = view.screen(drop.position);
        let icon = match drop.kind {
            crate::game::arena::loot::PickupKind::Ammo => "ammo",
            crate::game::arena::loot::PickupKind::Powerup(_) => "powerup",
        };
        let lift = if reduced {
            0.
        } else {
            (fx.time * 5. + drop.position[0]).sin() * 2.
        };
        c.rect(q.x, q.y + 9., 16., 4., 0x101417);
        c.image(q.x, q.y + lift, 32., 32., art.items[icon].clone(), 0.12);
    }
    if !a.loot.notice.is_empty() {
        c.text(480., 124., &a.loot.notice, 20., GOLD);
    }
    let p = view.screen(a.player);
    for acid in &a.acid {
        if !view.visible(acid.position, 36.) && !view.visible(acid.landing, 36.) {
            continue;
        }
        let center = view.screen(acid.position);
        let impact = view.screen(acid.landing);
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
        if !view.visible(e.position, 50.)
            && !e.warning.is_some_and(|w| view.visible(w.center, w.radius))
        {
            continue;
        }
        let q = view.screen(e.position);
        let width = e.radius() * 3.6;
        combat::enemy(c, art, e, a, view, reduced);
        if let Some(warning) = &e.warning {
            let center = view.screen(warning.center);
            let color = if warning.ticks < 9 {
                0xff3d30
            } else {
                0xff9929
            };
            for i in 0..24 {
                let point = center
                    + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 24.) * warning.radius;
                c.rect(point.x, point.y, 5., 4., color);
            }
            c.text(center.x, center.y, "!", 23., color);
        }
        if let Some(elite) = &e.elite {
            c.text(
                q.x,
                q.y - width / 2. - 5.,
                elite.label(),
                13.,
                elite.color(),
            );
        }
        if e.boss {
            c.text(
                q.x,
                q.y - width / 2.,
                format!("F{} · {}", e.phase(), e.health),
                15.,
                GOLD,
            );
        }
    }
    combat::survivor(c, art, a, character, fx, view, reduced);
    for hit in &a.impacts {
        if !view.visible(hit.position, 48.) {
            continue;
        }
        let point = view.screen(hit.position);
        if hit.critical && hit.age < 6 {
            for sign in [-1., 1.] {
                c.rect(point.x + sign * 14., point.y, 6., 3., GOLD);
                c.rect(point.x, point.y + sign * 14., 3., 6., GOLD);
            }
        }
        if settings.damage_numbers {
            let y = point.y - 20. - if reduced { 0. } else { hit.age as f32 * 1.8 };
            let label = if hit.critical {
                format!("{}!", hit.damage)
            } else {
                hit.damage.to_string()
            };
            let size = if hit.critical { 20. } else { 15. };
            c.text(point.x + 1., y + 1., &label, size, 0x090d12);
            c.text(
                point.x,
                y,
                label,
                size,
                if hit.critical { GOLD } else { WHITE },
            );
        }
    }
    if a.reload_ticks > 0 {
        let width = 42. * (1. - a.reload_ticks as f32 / a.reload_duration.max(1) as f32);
        c.rect(p.x, p.y + 24., 46., 7., 0x09151a);
        if width > 0. {
            c.rect(p.x - 21. + width / 2., p.y + 24., width, 3., MINT);
        }
    }
    if a.flash_ticks > 0 && !reduced {
        for i in 0..6 {
            let q = p + Vec2::new(a.aim[0], -a.aim[1]) * (22. + i as f32 * 9.);
            c.rect(q.x, q.y, 8. - i as f32, 6. - i as f32, GOLD);
        }
    }
    crate::presentation::ordnance::draw(c, a, view, reduced, art);
    crate::presentation::status::draw(c, a, view, reduced);
    view.overlay(c, a);
    crate::presentation::status::hud(c, a);
    combat::threats(c, a, fx, view);
    wave_status(c, a);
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
    let wave_name = match a.special {
        Special::Regular => "Horda",
        Special::Rush => "Asalto",
        Special::Siege => "Asedio",
        Special::Boss => "Jefe",
    };
    let phase = if a.remaining_break_ticks > 0 {
        format!(
            "{wave_name} en {} s",
            a.remaining_break_ticks.div_ceil(TICKS_PER_SECOND)
        )
    } else {
        format!("{wave_name} · {}", a.enemies.len())
    };
    c.text(
        if settings.show_fps { 795. } else { 818. },
        18.,
        phase,
        17.,
        GOLD,
    );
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
        combat::rarity(&current.rarity_id),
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

fn wave_status(c: &mut Canvas, a: &Arena) {
    use crate::game::events::EventKind;
    c.text(30., 294., level_name(a.level), 14., MINT);
    match a.modifier {
        Modifier::Standard => {}
        Modifier::Frenzy => c.text(30., 311., "Frenesí", 12., GOLD),
        Modifier::Scavenger => c.text(30., 311., "Carroñero", 11., GOLD),
    }
    let label = match a.event.kind {
        EventKind::None => return,
        EventKind::Overdrive => "Disparo acelerado",
        EventKind::Salvage => "Doble chatarra por baja",
        EventKind::HoldGround => "Reto · Evita el daño para ganar $500",
    };
    let seconds = a.event.remaining_seconds();
    if seconds == 0 {
        return;
    }
    let prefix = if a.remaining_break_ticks > 0 {
        "Próximo · "
    } else {
        ""
    };
    c.text(
        480.,
        454.,
        format!("{prefix}{label} · {seconds} s"),
        15.,
        GOLD,
    );
}
