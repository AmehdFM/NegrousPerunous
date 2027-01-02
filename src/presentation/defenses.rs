use super::{Canvas, GOLD, MINT, View, WHITE};
use crate::game::construction::Defenses;

const INK: u32 = 0x070f16;
const STEEL: u32 = 0x364653;
const EDGE: u32 = 0x819a9c;
const ALERT: u32 = 0xf24a37;

pub fn draw(c: &mut Canvas, defenses: &Defenses, view: View) {
    let previous_depth = c.depth;
    c.depth = -1.5;

    for structure in &defenses.structures {
        if !view.visible(structure.position, 26.) {
            continue;
        }
        let powered = defenses.powered_at(structure.position);
        let position = view.screen(structure.position);
        let mut block = |dx: f32, dy: f32, width, height, tint| {
            c.rect(position.x + dx, position.y + dy, width, height, tint);
        };
        let radius = structure.radius();
        let size = 2. * radius;
        block(0., radius - 3., size + 4., 6., INK);
        let [ux, uy] = structure.direction();
        {
            let mut block = |x: f32, y: f32, w, h, tint| {
                let (width, height) = if ux == 0. { (h, w) } else { (w, h) };
                block(ux * x + uy * y, -uy * x + ux * y, width, height, tint);
            };
            match structure.id.as_str() {
                "generator" => {
                    block(-10., -13., 6., 12., STEEL);
                    block(0., 0., 40., 28., INK);
                    block(
                        0.,
                        -2.,
                        36.,
                        20.,
                        if structure.health == 0 {
                            STEEL
                        } else {
                            0x636d37
                        },
                    );
                    block(0., -11., 36., 2., 0xb0af63);
                    for dy in [-6., -2., 2.] {
                        block(-8., dy, 14., 2., INK);
                    }
                    block(9., -2., 12., 10., INK);
                    block(9., -3., 8., 4., if powered { MINT } else { ALERT });
                    block(0., 9., 40., 3., GOLD);
                    for dx in [-18., 18.] {
                        block(dx, 12., 3., 8., GOLD);
                    }
                }
                "barricade" => {
                    block(0., 0., 28., 22., INK);
                    for dy in [-8., -1., 6.] {
                        block(0., dy, 30., 5., 0x91512f);
                        block(0., dy - 2., 30., 2., 0xe4a461);
                    }
                    for dx in [-10., 10.] {
                        block(dx, 0., 4., 26., STEEL);
                        block(dx, -8., 2., 2., WHITE);
                    }
                }
                "reinforced_gate" => {
                    block(0., 0., 28., 22., INK);
                    for dx in [-11., 11.] {
                        block(dx, 0., 6., 26., EDGE);
                        block(dx, 0., 4., 12., MINT);
                    }
                    for dy in [-7., 0., 7.] {
                        block(0., dy, 16., 4., STEEL);
                    }
                }
                "mechanical_trap" => {
                    block(0., 0., 26., 18., INK);
                    for dx in [-9., -3., 3., 9.] {
                        block(dx, 1., 5., 12., STEEL);
                        block(dx, -4., 3., 8., WHITE);
                        block(dx, 6., 3., 3., ALERT);
                    }
                }
                "medical_post" => {
                    block(0., 0., 26., 22., INK);
                    block(0., 0., 22., 18., 0x6e2637);
                    let tint = if powered { WHITE } else { STEEL };
                    block(0., 0., 6., 14., tint);
                    block(0., 0., 14., 6., tint);
                }
                "turret" => {
                    block(0., 5., 16., 12., STEEL);
                    block(0., -5., 22., 16., INK);
                    block(0., -6., 18., 10., 0x697249);
                    block(0., -10., 18., 2., EDGE);
                    block(-5., -5., 4., 4., if powered { ALERT } else { INK });
                    block(11., -4., 16., 6., INK);
                    block(11., -5., 12., 2., EDGE);
                    for dx in [-9., 9.] {
                        block(dx, 9., 5., 6., GOLD);
                    }
                }
                "electric_trap" => {
                    block(0., 6., 28., 10., STEEL);
                    block(0., 5., 16., 2., GOLD);
                    for dx in [-11., 11.] {
                        block(dx, -2., 6., 18., INK);
                        block(dx, -9., 6., 3., EDGE);
                        block(dx, -3., 6., 3., if powered { MINT } else { STEEL });
                    }
                    if powered {
                        for (dx, dy) in [(-7., -9.), (-3., -7.), (1., -5.), (5., -7.), (9., -9.)] {
                            block(dx, dy, 5., 3., 0x7ff5ff);
                        }
                    }
                }
                "spotlight" => {
                    block(0., 4., 4., 14., EDGE);
                    block(0., 9., 18., 3., GOLD);
                    block(0., -5., 22., 16., INK);
                    block(0., -5., 18., 12., if powered { GOLD } else { STEEL });
                    for dx in [-4., 4.] {
                        block(dx, -5., 5., 8., if powered { WHITE } else { EDGE });
                    }
                }
                _ => block(0., 0., size, size, STEEL),
            }
        }
        if structure.level > 1 {
            for i in 0..structure.level {
                block(-6. + 6. * i as f32, radius + 2., 4., 3., GOLD);
            }
        }
        if structure.id == "generator" {
            block(0., radius + 8., size, 4., INK);
            let fuel = size * structure.fuel as f32 / structure.fuel_capacity() as f32;
            if fuel > 0. {
                block(
                    (fuel - size) / 2.,
                    radius + 8.,
                    fuel,
                    2.,
                    if structure.fuel < 30 { ALERT } else { GOLD },
                );
            }
        }
        if structure.health < structure.max_health {
            let remaining = size * structure.health as f32 / structure.max_health as f32;
            block(0., -radius - 5., size + 2., 4., INK);
            if structure.health > 0 {
                block(
                    (remaining - size) / 2.,
                    -radius - 5.,
                    remaining,
                    2.,
                    if remaining < radius { ALERT } else { MINT },
                );
            }
        }
    }
    c.depth = previous_depth;
}

pub fn stations(
    c: &mut Canvas,
    arena: &crate::game::arena::Arena,
    time: f32,
    reduced: bool,
    view: View,
) {
    use crate::game::economy::Station;
    let depth = c.depth;
    c.depth = -1.3;
    for (index, position) in crate::game::economy::BOXES.into_iter().enumerate() {
        if index != arena.stations.active && view.visible(position, 16.) {
            let [x, y] = view.screen(position).to_array();
            c.rect(x, y, 32., 22., INK);
            c.rect(x, y - 6., 26., 3., STEEL);
            c.rect(x, y + 7., 26., 2., STEEL);
            c.rect(x, y, 6., 6., STEEL);
        }
    }
    for (kind, position) in arena.stations.positions() {
        if !view.visible(position, 16.) {
            continue;
        }
        let [x, y] = view.screen(position).to_array();
        let (tint, symbol) = match kind {
            Station::Roulette => (GOLD, "?"),
            Station::Ammo => (MINT, "III"),
            Station::Armor => (0x75b8ff, "A"),
            Station::Weapons => (0xff8f40, "+"),
            Station::Perks => (0xca91ff, "P"),
        };
        if kind == Station::Roulette {
            let length = (y - 99.).max(1.);
            let pulse = if reduced { 0. } else { (time * 5.).sin() * 3. };
            c.rect(x, y - length / 2., 11. + pulse, length, 0xb16c1b);
            c.rect(x, y - length / 2., 4., length, GOLD);
            c.rect(x, y - length / 2., 2., length, WHITE);
            for offset in [-11., 11.] {
                c.rect(x + offset, y - 21., 4., 4., GOLD);
            }
        }
        c.rect(x, y, 32., 26., INK);
        c.rect(x, y - 10., 26., 3., tint);
        c.rect(x, y + 11., 26., 2., STEEL);
        for dx in [-13., 13.] {
            c.rect(x + dx, y + 2., 3., 14., STEEL);
        }
        if view.visible(position, -8.) {
            c.text(x, y + 1., symbol, 15., tint);
        }
    }
    c.depth = depth;
}
