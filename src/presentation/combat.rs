use super::*;
use crate::game::{
    abilities::SkillAction,
    arena::{Arena, Enemy},
};

pub fn rarity(id: &str) -> u32 {
    match id {
        "uncommon" => 0x90ee7c,
        "rare" => 0x61bcff,
        "epic" => 0xd491fc,
        "legendary" => GOLD,
        "mythic" => 0xff5864,
        _ => WHITE,
    }
}

pub fn enemy(c: &mut Canvas, art: &art::Art, enemy: &Enemy, a: &Arena, view: View, reduced: bool) {
    let q = view.screen(enemy.position);
    let facing = view.screen(a.player) - q;
    let width = enemy.radius() * 3.6;
    let age = a.tick_number.wrapping_sub(enemy.spawn_tick);
    let static_pose = reduced || enemy.statuses.disabled();
    let phase = if static_pose {
        0.
    } else {
        age as f32 * if enemy.id == "runner" { 0.53 } else { 0.31 }
    };
    let stride = phase.sin();
    let attacking = enemy.warning.is_some() || facing.length() < enemy.radius() + 15.;
    let frame = if attacking {
        3
    } else if stride > 0.5 {
        1
    } else if stride < -0.5 {
        2
    } else {
        0
    };
    let appear = if reduced {
        1.
    } else {
        (age as f32 / 8.).min(1.)
    };
    let lunge = if attacking {
        facing.normalize_or_zero() * stride.max(0.) * 5.
    } else {
        Vec2::ZERO
    };
    c.rect(q.x, q.y + width * 0.39, width * 0.57, 4., 0x10171a);
    if let Some(frames) = art.enemies.get(&enemy.id) {
        let height = width * (0.4 + 0.6 * appear);
        c.image(
            q.x + lunge.x,
            q.y + (width - height) * 0.4 - stride.abs() * 2. + lunge.y,
            if facing.x > 0. { -width } else { width },
            height,
            frames[frame].clone(),
            0.5,
        );
    } else {
        c.rect(q.x, q.y, width, width, 0xbf5750);
    }
    if enemy.supported || enemy.investigating || enemy.targeting_structure {
        let tint = if enemy.targeting_structure {
            0xff7658
        } else if enemy.investigating {
            GOLD
        } else {
            0x89cdfb
        };
        c.rect(q.x, q.y + width * 0.4, 10., 2., tint);
    }
    if a.abilities.running(SkillAction::MarkTargets) {
        for dx in [-8., 8.] {
            c.rect(q.x + dx, q.y - 16., 6., 3., 0xff5950);
        }
    }
}

pub fn survivor(
    c: &mut Canvas,
    art: &art::Art,
    a: &Arena,
    character: usize,
    fx: &atmosphere::Atmosphere,
    view: View,
    reduced: bool,
) {
    let p = view.screen(a.player);
    let stride = if fx.walking && !reduced {
        let sign = if fx.direction.dot(Vec2::from(a.aim)) < 0. {
            -1.
        } else {
            1.
        };
        sign * (fx.time * 14.).sin()
    } else {
        0.
    };
    let frame = if stride > 0.5 {
        1
    } else if stride < -0.5 {
        2
    } else {
        0
    };
    let facing = if a.aim[0] < 0. { -1. } else { 1. };
    let pivot = p - Vec2::Y * stride.abs() * 2.
        + Vec2::new(fx.direction.x, -fx.direction.y) * stride.abs() * 1.5;
    if fx.skill_ticks > 0 && !reduced {
        let phase = 1. - fx.skill_ticks as f32 / 15.;
        let origin = view.screen(fx.cast_origin.to_array());
        match a.abilities.passive() {
            "melee_leech" => {
                for i in 1..=4 {
                    let location = origin.lerp(p, i as f32 * 0.2);
                    c.overlay(
                        &art.survivors[character][1],
                        location,
                        Vec2::splat(40.),
                        0.,
                        color(0xe84c31).with_alpha((1. - phase) * 0.4),
                        0.79,
                    );
                }
            }
            "recovery" => {
                for i in 0..4 {
                    let point = p + Vec2::new(
                        -24. + 16. * i as f32,
                        10. - phase * 36. - 9. * (i % 2) as f32,
                    );
                    c.rect(point.x, point.y, 9., 3., MINT);
                    c.rect(point.x, point.y, 3., 9., MINT);
                }
            }
            "steady_aim" => {
                for i in 0..3 {
                    c.rect(
                        p.x - 6. + i as f32 * 6.,
                        p.y - 20. - phase * 11.,
                        4.,
                        10.,
                        GOLD,
                    );
                }
            }
            "resistance" => {
                let destination = origin
                    + Vec2::new(a.aim[0], -a.aim[1])
                        * crate::game::world::ray_distance(
                            fx.cast_origin.to_array(),
                            a.aim,
                            130.,
                            1.,
                        );
                let center = if a.abilities.running(SkillAction::InfectionCloud) {
                    p
                } else {
                    destination
                };
                for i in 0..16 {
                    let q = center
                        + Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_8) * phase * 125.;
                    c.rect(q.x, q.y, 6., 5., 0xb5e95e);
                }
            }
            _ => {}
        }
    }
    c.image(
        pivot.x,
        pivot.y,
        42. * facing,
        42.,
        art.survivors[character][frame].clone(),
        1.,
    );
    let current = &a.loadout[a.slot];
    let id = if a.magazine == 0 && current.reserve == 0 && !atmosphere::melee(&a.weapon) {
        "knife"
    } else {
        &a.weapon
    };
    let Some(sprite) = art.weapons.get(id) else {
        return;
    };
    let reload = if a.reload_ticks > 0 && !reduced {
        (std::f32::consts::PI * a.reload_ticks as f32 / a.reload_duration.max(1) as f32).sin()
    } else {
        0.
    };
    let recoil = if reduced { 0. } else { fx.kick };
    let swing = if atmosphere::melee(id) {
        recoil * 1.45
    } else {
        0.
    };
    let angle = a.aim[1].atan2(a.aim[0]) + facing * (reload * 0.95 + swing);
    let dir = Vec2::new(angle.cos(), -angle.sin());
    let hand = pivot + Vec2::new(3. * facing, 3.);
    let center = hand + dir * (8. - recoil * 3.);
    let tint = rarity(&current.rarity_id);
    if tint != WHITE {
        c.overlay(
            &art.glow,
            center,
            Vec2::new(38., 20.),
            angle,
            color(tint).with_alpha(0.74),
            1.01,
        );
    }
    c.overlay(
        sprite,
        center,
        Vec2::new(34., 12.75 * facing),
        angle,
        Color::WHITE,
        1.04,
    );
    if reload > 0.2 {
        let clip = hand + Vec2::Y * (7. + reload * 8.);
        let old = c.depth;
        c.depth = 1.05;
        c.rect(clip.x, clip.y, 6., 10., 0x071216);
        c.rect(clip.x, clip.y - 2., 4., 5., GOLD);
        c.depth = old;
    }
    if let Some(skill) = [
        SkillAction::InfiniteAmmo,
        SkillAction::Fury,
        SkillAction::PiercingShots,
    ]
    .into_iter()
    .find(|&s| a.abilities.running(s))
    {
        let tint = match skill {
            SkillAction::Fury => 0xf4544e,
            SkillAction::InfiniteAmmo => GOLD,
            _ => MINT,
        };
        for i in 0..8 {
            let angle = if reduced { 0. } else { fx.time * 2. };
            let point = p + Vec2::from_angle(angle + std::f32::consts::FRAC_PI_4 * i as f32) * 25.;
            c.rect(point.x, point.y, 4., 4., tint);
        }
    }
}

fn pointer(c: &mut Canvas, p: Vec2, direction: Vec2, tint: u32) {
    for side in [-1., 1.] {
        let q = p - direction * 4. + direction.perp() * side * 3.;
        let angle = (-direction.y).atan2(direction.x) + side * 0.6;
        let transform = c
            .at(q.x, q.y, 3.75)
            .with_rotation(Quat::from_rotation_z(angle));
        c.pool.sprite(
            c.commands,
            Sprite::from_color(color(tint), Vec2::new(12., 4.) * c.scale),
            transform,
        );
    }
}

pub fn threats(c: &mut Canvas, a: &Arena, fx: &atmosphere::Atmosphere, view: View) {
    let center = Vec2::new(480., 270.);
    let mut edges = [None; 16];
    for enemy in &a.enemies {
        if view.visible(enemy.position, 0.) {
            continue;
        }
        let diff = view.screen(enemy.position) - center;
        let angle = diff.y.atan2(diff.x);
        let index = ((angle * 8. / std::f32::consts::PI).round() as i32).rem_euclid(16) as usize;
        let score = if enemy.boss {
            0.
        } else {
            diff.length_squared()
        };
        if edges[index].is_none_or(|(distance, _)| score < distance) {
            edges[index] = Some((score, diff));
        }
    }
    for (distance, diff) in edges.into_iter().flatten() {
        let point = center + diff / (diff.x.abs() / 411.).max(diff.y.abs() / 166.);
        pointer(
            c,
            point,
            diff.normalize(),
            if distance == 0. { GOLD } else { 0xfa6652 },
        );
    }
    if let Some(direction) = fx.incoming() {
        let p = (view.screen(a.player) + direction * 36.)
            .clamp(Vec2::new(74., 109.), Vec2::new(886., 431.));
        pointer(c, p, direction, 0xff4238);
        pointer(c, p - direction * 7., direction, WHITE);
    }
    if let Some(boss) = a.enemies.iter().find(|e| e.boss) {
        let name = if boss.id == "executioner" {
            "VERDUGO"
        } else {
            "ABOMINACIÓN"
        };
        let health = boss.health as f32 / boss.maximum_health.max(1) as f32;
        c.rect(480., 106., 286., 21., 0x10121a);
        c.rect(480., 114., 276., 4., 0x45181e);
        c.rect(342. + 138. * health, 114., 276. * health, 4., 0xed5740);
        c.text(
            480.,
            104.,
            format!("{name} · F{} · {} PV", boss.phase(), boss.health),
            14.,
            WHITE,
        );
    }
}
