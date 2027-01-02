use super::*;
use crate::game::{arena::Arena, world};

fn point([x, y]: [f32; 2]) -> Vec2 {
    Vec2::new(480. + x, 270. - y)
}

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
    stains: Vec<Vec2>,
    pub time: f32,
    pub walking: bool,
    damage: u8,
    trace: Option<(Vec2, Vec2)>,
}
impl Canvas<'_, '_, '_> {
    fn overlay(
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
                custom_size: Some(size * self.scale),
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
    pub fn step(&mut self, reduced: bool, walking: bool) {
        self.time += 1. / 30.;
        self.walking = walking;
        self.damage = self.damage.saturating_sub(1);
        self.trace = None;
        if reduced {
            self.particles.clear();
            self.stains.clear();
            return;
        }
        self.particles.retain_mut(|p| {
            p.life -= 1;
            p.center += p.velocity;
            match p.material {
                Material::Brass => {
                    p.velocity *= 0.96;
                    p.velocity.y += 0.31;
                }
                Material::Smoke => {
                    p.velocity *= 0.9;
                    p.velocity.y -= 0.07;
                }
                Material::Blood => p.velocity *= 0.79,
                Material::Spark => p.velocity *= 0.84,
            }
            p.life > 0 && (60.0..900.).contains(&p.center.x) && (95.0..445.).contains(&p.center.y)
        });
    }
    pub fn hurt(&mut self) {
        self.damage = 7;
    }
    pub fn impact(&mut self, pos: [f32; 2]) {
        let center = point(pos);
        if self.quality == 0 {
            return;
        }
        if self.stains.len() >= 16 * usize::from(self.quality) {
            self.stains.remove(0);
        }
        self.stains.push(center);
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
        if self.quality == 0 || melee(&a.last_weapon_id) {
            return;
        }
        let origin = point(a.player);
        let direction = Vec2::new(a.aim[0], -a.aim[1]);
        let reach = light_reach(a, 250.);
        let muzzle = origin + direction * 18.;
        if reach > 18. {
            self.trace = Some((muzzle, origin + direction * reach));
        }
        if self.particles.len() < self.budget() {
            self.particles.push(Particle {
                material: Material::Brass,
                center: origin + direction * 12.,
                velocity: direction.perp() * rand::random_range(1.4..2.8) - Vec2::Y * 2.8,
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
    pub fn draw(&self, c: &mut Canvas, art: &art::Art, a: &Arena, reduced: bool) {
        let p = point(a.player);
        let pulse = if reduced { 0. } else { (self.time * 4.).sin() };
        let powered = a.defenses.powered();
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
            if lamp.health == 0 || !powered {
                continue;
            }
            let q = point(lamp.position);
            match lamp.id.as_str() {
                "spotlight" => glow(c, q, 218., 0xffda83, 0.58),
                "generator" => glow(c, q, 106., 0x18edcf, 0.36 + pulse * 0.05),
                "electric_trap" => glow(c, q, 88., 0x32bcff, 0.48),
                _ => (),
            }
        }
        for q in [Vec2::new(150., 175.), Vec2::new(808., 365.)] {
            glow(c, q, 160., 0xff3018, 0.26 + pulse * 0.16);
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
        for pos in &self.stains {
            c.overlay(
                &art.glow,
                *pos,
                Vec2::new(42., 29.),
                0.,
                color(0x8d1009).with_alpha(0.96),
                -2.4,
            );
        }
        if let Some((start, end)) = self.trace {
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
            let q = particle.center;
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
fn melee(id: &str) -> bool {
    matches!(id, "knife" | "bat" | "machete" | "axe" | "chainsaw")
}
fn light_reach(a: &Arena, max: f32) -> f32 {
    let mut d = 0.;
    while d < max {
        let q = [
            a.player[0] + a.aim[0] * (d + 5.),
            a.player[1] + a.aim[1] * (d + 5.),
        ];
        if q[0].abs() > 420. || q[1].abs() > 175. || !world::clear(a.player, q) {
            break;
        }
        d += 5.;
    }
    d
}
