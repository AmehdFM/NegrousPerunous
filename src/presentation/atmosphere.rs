use super::*;
use crate::game::{arena::Arena, world};

#[derive(Clone, Copy)]
enum Material {
    Spark,
    Blood,
    Brass,
    Smoke,
}

struct Particle {
    material: Material,
    center: Vec2,
    velocity: Vec2,
    life: u8,
    tint: u32,
}
#[derive(Default)]
pub struct Atmosphere {
    particles: Vec<Particle>,
    quality: u8,
    stains: Vec<(Vec2, f32)>,
    remains: Vec<([f32; 2], String, f32, f32)>,
    scars: Vec<([f32; 2], f32)>,
    incoming: Option<Vec2>,
    pub(super) kick: f32,
    shake: f32,
    pub time: f32,
    pub walking: bool,
    previous: Vec2,
    pub(super) direction: Vec2,
    cooldown: u32,
    charge: u8,
    pub(super) skill_ticks: u8,
    pub(super) cast_origin: Vec2,

    damage: u8,
}
impl Canvas<'_, '_, '_> {
    pub(super) fn overlay(
        &mut self,
        texture: &Handle<Image>,
        center: Vec2,
        size: Vec2,
        angle: f32,
        tint: Color,
        z: f32,
    ) {
        let transform = self
            .at(center.x, center.y, z)
            .with_rotation(Quat::from_rotation_z(angle));
        self.pool.sprite(
            self.commands,
            Sprite {
                image: texture.clone(),
                color: tint,
                custom_size: Some(size.abs() * self.scale),
                flip_y: size.y < 0.,
                ..default()
            },
            transform,
        );
    }
}
impl Atmosphere {
    pub fn quality(&mut self, level: u8) {
        self.quality = level.min(3);
        self.particles.truncate(self.budget());
        self.stains.truncate(16 * usize::from(self.quality));
    }
    fn budget(&self) -> usize {
        32 * usize::from(self.quality)
    }
    pub fn incoming(&self) -> Option<Vec2> {
        self.incoming.filter(|_| self.damage > 0)
    }
    pub fn camera(&self, reduced: bool) -> Vec2 {
        if reduced {
            return Vec2::ZERO;
        }
        Vec2::from_angle(self.time * 79.) * self.shake
    }
    pub fn step(&mut self, reduced: bool, walking: bool, a: &Arena) {
        self.time += 1. / 30.;
        self.walking = walking;
        let player = Vec2::from(a.player);
        self.direction = (player - self.previous).normalize_or_zero();
        self.skill_ticks = self.skill_ticks.saturating_sub(1);
        if a.abilities.cooldown_ms() > self.cooldown || a.abilities.charge() < self.charge {
            self.skill_ticks = 15;
            self.cast_origin = self.previous;
        }
        self.previous = player;
        self.cooldown = a.abilities.cooldown_ms();
        self.charge = a.abilities.charge();
        self.damage = self.damage.saturating_sub(1);

        self.kick = (self.kick - 0.24).max(0.);
        self.shake = (self.shake - 0.55).max(0.);
        if reduced {
            self.remains.clear();
            self.scars.clear();
            self.particles.clear();
            self.stains.clear();
            return;
        }
        self.stains.retain(|(_, t)| self.time - t < 24.);
        self.remains.retain(|(_, _, _, t)| self.time - t < 5.);
        self.scars.retain(|(_, t)| self.time - t < 14.);
        for (&position, (kind, radius)) in a.casualties.iter().zip(&a.casualty_types) {
            if self.remains.len() >= usize::from(self.quality) * 4 {
                self.remains.remove(0);
            }
            self.remains
                .push((position, kind.clone(), *radius, self.time));
        }
        for trace in a.traces.iter().filter(|t| t.wall) {
            if self.scars.len() >= 24 {
                self.scars.remove(0);
            }
            self.scars.push((trace.end, self.time));
            self.burst(Vec2::from(trace.end), Material::Spark, 3);
        }
        for blast in a.ordnance.blasts.iter().filter(|b| b.age == 0) {
            let distance = Vec2::from(a.player).distance(blast.position.into());
            self.shake = self.shake.max((4. - distance / 100.).max(0.));
        }
        self.particles.retain_mut(|p| {
            p.life -= 1;
            p.center += p.velocity;
            match p.material {
                Material::Brass => {
                    p.velocity *= 0.96;
                    p.velocity.y -= 0.31;
                }
                Material::Smoke => {
                    p.velocity *= 0.9;
                    p.velocity.y += 0.07;
                }
                Material::Blood => p.velocity *= 0.79,
                Material::Spark => p.velocity *= 0.84,
            }
            p.life > 0
                && p.center.x.abs() <= world::BOUNDS[0]
                && p.center.y.abs() <= world::BOUNDS[1]
        });
    }
    pub fn hurt(&mut self, a: &Arena) {
        self.incoming = a.last_damage_position.and_then(|from| {
            let delta = Vec2::from(from) - Vec2::from(a.player);
            Vec2::new(delta.x, -delta.y).try_normalize()
        });
        self.shake = self.shake.max(2.);
        self.damage = 7;
    }
    pub fn impact(&mut self, pos: [f32; 2]) {
        let center = Vec2::from(pos);
        if self.quality == 0 {
            return;
        }
        if self.stains.len() >= 16 * usize::from(self.quality) {
            self.stains.remove(0);
        }
        self.stains.push((center, self.time));
        self.burst(center, Material::Blood, usize::from(self.quality) * 3);
    }
    fn burst(&mut self, center: Vec2, material: Material, count: usize) {
        for _ in 0..count.min(self.budget().saturating_sub(self.particles.len())) {
            let angle = rand::random::<f32>() * std::f32::consts::TAU;
            self.particles.push(Particle {
                material,
                center,
                velocity: Vec2::from_angle(angle) * rand::random_range(1.0..6.0),
                life: rand::random_range(5..14),
                tint: match material {
                    Material::Blood => {
                        if rand::random() {
                            0xbd382d
                        } else {
                            0x821528
                        }
                    }
                    _ => GOLD,
                },
            });
        }
    }
    pub fn shot(&mut self, a: &Arena) {
        self.kick = 1.;
        if self.quality == 0 || melee(&a.last_weapon_id) {
            return;
        }
        let origin = Vec2::from(a.player);
        let direction = Vec2::from(a.aim);

        let muzzle = origin + direction * 18.;

        if self.particles.len() < self.budget() {
            self.particles.push(Particle {
                material: Material::Brass,
                center: origin + direction * 12.,
                velocity: Vec2::Y * 2.8 - direction.perp() * rand::random_range(1.4..2.8),
                life: 21,
                tint: 0xeab055,
            });
        }
        for _ in 1..self.quality {
            if self.particles.len() >= self.budget() {
                break;
            }
            self.particles.push(Particle {
                material: Material::Smoke,
                center: muzzle,
                velocity: direction * rand::random_range(1.2..3.1)
                    + direction.perp() * rand::random_range(-0.9..0.9),
                life: 16,
                tint: 0xc4c8c0,
            });
        }
        self.burst(muzzle, Material::Spark, usize::from(self.quality) * 2);
    }
    pub fn draw(&self, c: &mut Canvas, art: &art::Art, a: &Arena, reduced: bool, view: View) {
        let p = view.screen(a.player);
        let pulse = if reduced { 0. } else { (self.time * 4.).sin() };
        let powered = a.defenses.powered_at(a.player);
        if !powered {
            let transform = c.at(480., 270., -2.8);
            c.pool.sprite(
                c.commands,
                Sprite::from_color(
                    color(0x000516).with_alpha(0.54),
                    Vec2::new(840., 350.) * c.scale,
                ),
                transform,
            );
        }
        let glow = |c: &mut Canvas, center: Vec2, r: f32, tint: u32, alpha: f32| {
            c.overlay(
                &art.glow,
                center,
                Vec2::splat(r),
                0.,
                color(tint).with_alpha(alpha),
                -1.0,
            );
        };
        for lamp in &a.defenses.structures {
            if lamp.health == 0
                || !a.defenses.powered_at(lamp.position)
                || !view.visible(lamp.position, 109.)
            {
                continue;
            }
            let q = view.screen(lamp.position);
            match lamp.id.as_str() {
                "spotlight" => glow(
                    c,
                    q + Vec2::from(lamp.direction()) * Vec2::new(48., -48.),
                    218.,
                    0xffda83,
                    0.58,
                ),
                "generator" => glow(c, q, 106., 0x18edcf, 0.36 + pulse * 0.05),
                "electric_trap" => glow(c, q, 88., 0x32bcff, 0.48),
                _ => (),
            }
        }
        for position in [[-330., 95.], [328., -95.]] {
            if view.visible(position, 80.) {
                glow(
                    c,
                    view.screen(position),
                    160.,
                    0xff3018,
                    0.26 + pulse * 0.16,
                );
            }
        }
        let dir = Vec2::new(a.aim[0], -a.aim[1]);
        let range = light_reach(a, 180.);
        c.overlay(
            &art.beam,
            p + dir * range * 0.5,
            Vec2::new(range, range * 0.68),
            a.aim[1].atan2(a.aim[0]),
            color(0xffdb8b).with_alpha(if powered { 0.38 } else { 0.58 }),
            -0.8,
        );
        glow(c, p, 90., 0xffdfab, 0.22);
        if reduced {
            return;
        }
        if a.flash_ticks > 0 && !melee(&a.last_weapon_id) {
            glow(c, p + dir * 18., 122., 0xffaf38, 0.82);
        }
        for &(position, _) in &self.scars {
            if view.visible(position, 4.) {
                let p = view.screen(position);
                c.rect(p.x, p.y, 5., 4., 0x080d14);
                c.rect(p.x, p.y + 2., 3., 1., 0x9c8661);
            }
        }
        for (position, id, radius, time) in &self.remains {
            if view.visible(*position, 42.)
                && let Some(frames) = art.enemies.get(id)
            {
                let elapsed = self.time - time;
                let fall = (elapsed * 5.).min(1.);
                c.overlay(
                    &frames[0],
                    view.screen(*position),
                    Vec2::new(3.6 - 1.6 * fall, 3.6) * *radius,
                    fall * 1.57,
                    color(0xb27f77).with_alpha((5. - elapsed).min(0.8)),
                    -2.2,
                );
            }
        }
        for (pos, _) in &self.stains {
            if !view.visible(pos.to_array(), 21.) {
                continue;
            }
            c.overlay(
                &art.glow,
                view.screen(pos.to_array()),
                Vec2::new(42., 29.),
                0.,
                color(0x8d1009).with_alpha(0.96),
                -2.4,
            );
        }
        for trace in &a.traces {
            let start = Vec2::from(trace.start);
            let end = Vec2::from(trace.end);
            let start = view.screen(start.to_array());
            let end = view.screen(end.to_array());
            if trace.wall {
                c.rect(end.x, end.y, 5., 5., GOLD);
                c.rect(end.x - 3., end.y - 4., 3., 3., WHITE);
            }
            let d = end - start;
            let transform = c
                .at((end.x + start.x) / 2., (end.y + start.y) / 2., 0.8)
                .with_rotation(Quat::from_rotation_z((-d.y).atan2(d.x)));
            c.pool.sprite(
                c.commands,
                Sprite::from_color(
                    color(GOLD).with_alpha(0.6),
                    Vec2::new(d.length(), 1.5) * c.scale,
                ),
                transform,
            );
        }
        for particle in &self.particles {
            let position = particle.center.to_array();
            if !view.visible(position, 16.) {
                continue;
            }
            let q = view.screen(position);
            match particle.material {
                Material::Smoke => {
                    let life = f32::from(particle.life) / 16.;
                    c.overlay(
                        &art.glow,
                        q,
                        Vec2::splat(32. - life * 20.),
                        0.,
                        color(particle.tint).with_alpha(life * 0.66),
                        1.1,
                    );
                }
                Material::Brass => {
                    let transform = c
                        .at(q.x, q.y, 1.1)
                        .with_rotation(Quat::from_rotation_z(f32::from(particle.life) * 0.55));
                    c.pool.sprite(
                        c.commands,
                        Sprite::from_color(color(particle.tint), Vec2::new(4.5, 2.) * c.scale),
                        transform,
                    );
                }
                Material::Blood => c.rect(q.x, q.y, 3., 3., particle.tint),
                Material::Spark => c.rect(q.x, q.y, 3., 2., particle.tint),
            }
        }
        if self.damage > 0 {
            for y in [97., 443.] {
                c.rect(480., y, 840., 4., 0xc43229);
            }
        }
    }
}
pub(super) fn melee(id: &str) -> bool {
    matches!(id, "knife" | "bat" | "machete" | "axe" | "chainsaw")
}
fn light_reach(a: &Arena, max: f32) -> f32 {
    let clear = |distance: f32| {
        let position = [
            a.player[0] + a.aim[0] * distance,
            a.player[1] + a.aim[1] * distance,
        ];
        position[0].abs() <= world::BOUNDS[0]
            && position[1].abs() <= world::BOUNDS[1]
            && a.environment.clear(a.player, position)
    };
    if clear(max) {
        return max;
    }
    let (mut near, mut far) = (0., max);
    while far - near > 1. {
        let middle = (near + far) * 0.5;
        if clear(middle) {
            near = middle;
        } else {
            far = middle;
        }
    }
    near
}
