use super::*;
use crate::game::{arena::Arena, world};

fn point([x, y]: [f32; 2]) -> Vec2 {
    Vec2::new(480. + x, 270. - y)
}

struct Particle {
    center: Vec2,
    velocity: Vec2,
    life: u8,
    tint: u32,
}
#[derive(Default)]
pub struct Atmosphere {
    sparks: Vec<Particle>,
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
    pub fn step(&mut self, reduced: bool, walking: bool) {
        self.time += 1. / 30.;
        self.walking = walking;
        self.damage = self.damage.saturating_sub(1);
        self.trace = None;
        if reduced {
            self.sparks.clear();
            self.stains.clear();
            return;
        }
        self.sparks.retain_mut(|p| {
            p.life -= 1;
            p.center += p.velocity;
            p.velocity *= 0.84;
            p.life > 0 && (60.0..900.).contains(&p.center.x) && (95.0..445.).contains(&p.center.y)
        });
    }
    pub fn hurt(&mut self) {
        self.damage = 7;
    }
    pub fn impact(&mut self, pos: [f32; 2]) {
        let center = point(pos);
        if self.stains.len() >= 32 {
            self.stains.remove(0);
        }
        self.stains.push(center);
        self.burst(center, 0xb4382d, 7);
    }
    fn burst(&mut self, center: Vec2, tint: u32, count: usize) {
        for _ in 0..count.min(60 - self.sparks.len()) {
            let angle = rand::random::<f32>() * std::f32::consts::TAU;
            self.sparks.push(Particle {
                center,
                velocity: Vec2::from_angle(angle) * rand::random_range(1.0..6.0),
                life: rand::random_range(5..14),
                tint,
            });
        }
    }
    pub fn shot(&mut self, a: &Arena) {
        let origin = point(a.player);
        let direction = Vec2::new(a.aim[0], -a.aim[1]);
        let reach = light_reach(a, 250.);
        self.trace = Some((origin + direction * 18., origin + direction * reach));
        self.burst(origin + direction * 18., GOLD, 4);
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
        if a.flash_ticks > 0 {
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
        for spark in &self.sparks {
            c.rect(spark.center.x, spark.center.y, 3., 2., spark.tint);
        }
        if self.damage > 0 {
            for y in [97., 443.] {
                c.rect(480., y, 840., 4., 0xc43229);
            }
        }
    }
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
