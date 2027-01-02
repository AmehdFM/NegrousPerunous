use super::*;
use crate::game::arena::{Arena, ordnance::BLAST_TICKS};

pub fn draw(c: &mut Canvas, a: &Arena, view: View, reduced: bool) {
    let old = c.depth;
    c.depth = 1.2;
    for round in &a.ordnance.rounds {
        if !view.visible(round.position, 50.) {
            continue;
        }
        let ground = view.screen(round.position);
        let p = ground - Vec2::Y * round.height;
        c.rect(ground.x, ground.y, 14., 5., 0x080e12);
        if round.frag {
            c.rect(p.x, p.y, 13., 14., 0x111b17);
            c.rect(p.x, p.y, 10., 10., 0x778948);
            c.rect(p.x - 2., p.y - 2., 4., 5., 0xc5e87e);
            c.rect(p.x + 2., p.y - 7., 8., 4., 0xe6c46b);
            c.rect(p.x + 5., p.y - 4., 3., 6., 0xced5c5);
        } else {
            c.rect(p.x, p.y, 14., 12., 0x291817);
            c.rect(p.x, p.y, 11., 8., 0xfc722d);
            c.rect(p.x, p.y, 6., 6., 0xffefac);
        }
    }
    for blast in &a.ordnance.blasts {
        if !view.visible(blast.position, blast.radius) {
            continue;
        }
        let p = view.screen(blast.position);
        let phase = (blast.age + 1) as f32 / BLAST_TICKS as f32;
        let radius = blast.radius * (1. - (1. - phase).powi(3));
        let count = if reduced { 12 } else { 32 };
        for i in 0..count {
            let dir = Vec2::from_angle(std::f32::consts::TAU * i as f32 / count as f32);
            let point = p + dir * radius;
            let size = 3. + (1. - phase) * 6.;
            c.rect(
                point.x,
                point.y,
                size,
                size,
                if phase < 0.35 { WHITE } else { GOLD },
            );
            if !reduced {
                let inner = p + dir * radius * (0.33 + 0.14 * (i % 4) as f32);
                c.rect(
                    inner.x,
                    inner.y,
                    size * 1.5,
                    size,
                    if i % 2 == 0 { 0xea5721 } else { 0x734437 },
                );
            }
        }
    }
    c.depth = old;
}
