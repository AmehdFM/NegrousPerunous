use super::{Canvas, MINT, View, WHITE};
use crate::game::{
    abilities::SkillAction, arena::Arena, session::TICKS_PER_SECOND, status::Effect,
};
use bevy::prelude::*;

fn badge(effect: Effect) -> (&'static str, u32) {
    match effect {
        Effect::Bleed => ("SANGRE", 0xff786d),
        Effect::Burn => ("FUEGO", 0xffac4b),
        Effect::Poison => ("VENENO", 0xbada55),
        Effect::Freeze => ("HIELO", 0x8de8ff),
        Effect::Shock => ("RAYO", 0xfae969),
        Effect::Stun => ("ATURD.", 0xe792fc),
        Effect::Slow => ("LENTO", 0x98b8ff),
    }
}

pub fn hud(c: &mut Canvas, a: &Arena) {
    for (index, (effect, ticks, stacks)) in a.statuses.iter().enumerate() {
        let y = 120. + 43. * index as f32;
        let (name, tint) = badge(effect);
        c.rect(930., y, 54., 39., 0x132529);
        c.rect(930., y - 18., 54., 2., tint);
        c.text(930., y - 6., name, 13., tint);
        let seconds = ticks.div_ceil(TICKS_PER_SECOND);
        let time = if stacks > 1 {
            format!("{seconds}s ×{stacks}")
        } else {
            format!("{seconds}s")
        };
        c.text(930., y + 9., time, 13., WHITE);
    }
}

pub fn draw(c: &mut Canvas, a: &Arena, view: View, reduced: bool) {
    let previous = c.depth;
    if a.abilities.running(SkillAction::InfectionCloud) {
        c.depth = -0.5;
        let center = view.screen(a.player);
        let count = if reduced { 16 } else { 40 };
        for i in 0..count {
            let delta = Vec2::from_angle(std::f32::consts::TAU * i as f32 / count as f32);
            let point = center + delta * 130.;
            c.rect(point.x, point.y, 5., 4., 0xa7ce54);
            if !reduced && i % 2 == 0 {
                let inner = center + delta * (76. + (i * 23 % 43) as f32);
                c.rect(inner.x, inner.y, 4., 3., 0x609237);
            }
        }
    }
    c.depth = 0.7;
    for summon in &a.summons {
        let drone = summon.action == SkillAction::CombatDrone;
        let ground = view.screen(summon.position);
        let mut p = ground;
        if drone {
            p.y -= 20.;
        }
        if let Some(target) = summon.target {
            let end = view.screen(target);
            let count = if reduced { 4 } else { 12 };
            for i in 1..=count {
                let q = p.lerp(end, i as f32 / count as f32);
                c.rect(q.x, q.y, 4., 2., MINT);
            }
        }
        if !view.visible(summon.position, 38.) {
            continue;
        }
        c.rect(ground.x, ground.y + 6., 19., 5., 0x0a1317);
        if drone {
            for side in [-1., 1.] {
                c.rect(p.x + side * 9., p.y, 10., 5., 0x778687);
                c.rect(p.x + side * 13., p.y - 4., 12., 3., MINT);
            }
        } else {
            c.rect(p.x, p.y + 5., 26., 9., 0x485861);
            c.rect(p.x, p.y + 8., 24., 3., MINT);
            let dir = summon
                .target
                .map(|q| (view.screen(q) - p).normalize_or_zero())
                .unwrap_or(Vec2::X);
            for length in [8., 12., 16.] {
                let q = p + dir * length;
                c.rect(q.x, q.y, 6., 6., 0xb7c7c3);
            }
        }
        c.rect(p.x, p.y, 18., 14., 0x09121b);
        c.rect(p.x, p.y - 1., 14., 9., 0x405566);
        c.rect(p.x, p.y, 8., 4., MINT);
    }
    c.depth = 1.4;
    for enemy in &a.enemies {
        if !view.visible(enemy.position, 20.) {
            continue;
        }
        let p = view.screen(enemy.position);
        let y = p.y + enemy.radius() * 1.8;
        let count = enemy.statuses.iter().take(3).count();
        for (index, (effect, _, stacks)) in enemy.statuses.iter().take(3).enumerate() {
            let x = p.x + (index as f32 - (count as f32 - 1.) * 0.5) * 10.;
            let height = 2. + 2. * stacks as f32;
            c.rect(x, y, 10., height + 2., 0x0a1419);
            c.rect(x, y, 7., height, badge(effect).1);
        }
    }
    c.depth = previous;
}
