use super::*;
use crate::game::arena::environment::Kind;

pub(super) fn draw(c: &mut Canvas, a: &Arena, view: View, reduced: bool) {
    for object in &a.environment.objects {
        let bounds = object.bounds;
        let [w, h] = bounds.half.map(|v| v * 2.);
        if !view.visible(bounds.center, w.max(h) / 2.) {
            continue;
        }
        let Vec2 { x, y } = view.screen(bounds.center);
        let ink = 0x10191c;
        let danger = 0xff5948;
        c.rect(x, y + 2., w + 2., h + 2., ink);
        match object.kind {
            Kind::Door => {
                c.rect(x, y, w, h, 0x4e595b);
                for offset in [-0.4, -0.2, 0., 0.2, 0.4] {
                    c.rect(x, y + offset * h, w - 2., 5., GOLD);
                }
                c.rect(x, y, 12., 16., PANEL);
                c.rect(x, y, 6., 6., danger);
            }
            Kind::Crate => {
                c.rect(x, y, w, h, 0x98654a);
                c.rect(x, y, w - 5., h - 5., 0x4e382e);
                for sign in [-1., 1.] {
                    c.rect(x + sign * w * 0.26, y, 3., h, 0xc49b6a);
                }
            }
            Kind::Barrel => {
                c.rect(x, y, w, h, 0x952c27);
                c.rect(x - 5., y, 3., h, 0xe75a36);
                for sign in [-1., 1.] {
                    c.rect(x, y + sign * 8., w + 2., 3., 0x686867);
                }
                c.rect(x, y, 8., 8., GOLD);
                c.rect(x, y, 3., 4., ink);
            }
            Kind::Grate | Kind::Oil => {
                let metal = object.kind == Kind::Grate;
                for i in 0..6 {
                    let offset = (i as f32 - 2.5) * h / 6.;
                    let width = if metal {
                        w
                    } else {
                        w * (0.85 - offset.abs() / h)
                    };
                    c.rect(
                        x,
                        y + offset,
                        width,
                        if metal { 2. } else { 5. },
                        if metal { 0x394b50 } else { 0x1c2434 },
                    );
                }
                if !metal {
                    c.rect(x - 12., y - 5., 16., 2., 0x49546a);
                }
            }
            Kind::Spikes | Kind::Steam => {
                let steam = object.kind == Kind::Steam;
                let period = if steam { 360 } else { 120 };
                let warning = a.tick_number % period >= period * 3 / 4 - 30;
                let tint = if object.active {
                    danger
                } else if warning {
                    GOLD
                } else {
                    MUTED
                };
                c.rect(x, y, w, h, 0x293739);
                for row in [-1., 0., 1.] {
                    for col in [-1., 0., 1.] {
                        let px = x + w * 0.32 * col;
                        let py = y + h * 0.29 * row;
                        c.rect(px, py, 6., 4., ink);
                        c.rect(px, py - 1., 3., if object.active { 8. } else { 2. }, tint);
                        if steam && object.active && !reduced {
                            let drift = (a.tick_number as f32 + px.abs()) % 24.;
                            c.rect(px, py - drift, 5. + drift / 4., 4., 0x97a7a5);
                        }
                    }
                }
                c.rect(x, y + h / 2., w, 2., tint);
            }
            Kind::Cache => {
                c.rect(x, y, w, h, 0x266256);
                c.rect(x, y, w, 4., MINT);
                c.rect(x, y, 4., h, MINT);
            }
        }
    }
}
