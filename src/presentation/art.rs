use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::collections::HashMap;
mod equipment;
pub type Frames = [Handle<Image>; 4];

#[derive(Resource)]
pub struct Art {
    pub characters: Vec<Handle<Image>>,
    pub enemies: HashMap<String, Frames>,
    pub survivors: Vec<Frames>,
    pub weapons: HashMap<String, Handle<Image>>,
    pub items: HashMap<String, Handle<Image>>,
    pub floors: Vec<Handle<Image>>,
    pub glow: Handle<Image>,
    pub beam: Handle<Image>,
}

pub fn build(images: &mut Assets<Image>) -> Art {
    Art {
        characters: (0..6)
            .map(|index| images.add(survivor(index, true).outlined().texture()))
            .collect(),
        survivors: (0..6).map(|i| survivor(i, false).frames(images)).collect(),
        weapons: equipment::weapons(images),
        items: equipment::items(images),
        enemies: ENEMIES
            .iter()
            .map(|&(id, palette, shape)| (id.to_owned(), enemy(palette, shape).frames(images)))
            .collect(),
        floors: crate::game::world::SECTORS
            .iter()
            .enumerate()
            .map(|(i, &center)| images.add(factory(i, center).texture()))
            .collect(),
        glow: images.add(light_mask(|x, y| {
            let distance = (2. * x - 1.).hypot(y);
            (1. - distance).max(0.).powi(2)
        })),
        beam: images.add(light_mask(|x, y| {
            let spread = (1. - y.abs() / (0.025 + 0.975 * x)).max(0.);
            spread * (1. - x * x)
        })),
    }
}

fn light_mask(alpha: impl Fn(f32, f32) -> f32) -> Image {
    let mut data = Vec::with_capacity(64 * 64 * 4);
    for y in 0..64 {
        for x in 0..64 {
            let intensity = alpha((x as f32 + 0.5) / 64., (y as f32 - 31.5) / 32.);
            data.extend_from_slice(&[255, 255, 255, (intensity * 255.) as u8]);
        }
    }
    let mut mask = Image::new(
        Extent3d {
            width: 64,
            height: 64,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    mask.sampler = ImageSampler::linear();
    mask
}

impl Pixels {
    fn texture(self) -> Image {
        let mut image = Image::new(
            Extent3d {
                width: self.width as u32,
                height: self.height as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            self.data
                .into_iter()
                .flat_map(|rgb| {
                    [
                        (rgb >> 16) as u8,
                        (rgb >> 8) as u8,
                        rgb as u8,
                        match rgb {
                            0 => 0,
                            CONTACT_SHADOW => 110,
                            _ => 255,
                        },
                    ]
                })
                .collect(),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        image.sampler = ImageSampler::nearest();
        image
    }
}

const CONTACT_SHADOW: u32 = 0x05070d;

struct Pixels {
    width: usize,
    height: usize,
    data: Vec<u32>,
}

impl Pixels {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            data: vec![0; width * height],
        }
    }

    fn rect(&mut self, x: usize, y: usize, w: usize, h: usize, color: u32) {
        for row in y..y + h {
            let start = row * self.width + x;
            self.data[start..start + w].fill(color);
        }
    }

    fn stamp(&mut self, left: usize, top: usize, pattern: &str, palette: &[u32]) {
        for (y, line) in pattern.lines().enumerate() {
            for (x, pixel) in line.bytes().enumerate() {
                if pixel != b'.' {
                    self.rect(left + x, top + y, 1, 1, palette[(pixel - b'0') as usize]);
                }
            }
        }
    }

    fn frames(self, images: &mut Assets<Image>) -> Frames {
        let feet = self.data.iter().rposition(|&pixel| pixel != 0).unwrap() / self.width;
        std::array::from_fn(|frame| {
            let mut pose = Self::new(self.width, self.height);
            for (index, &color) in self.data.iter().enumerate().filter(|&(_, v)| *v != 0) {
                let x = index % self.width;
                let y = index / self.width;
                let leg = y + 3 >= feet;
                let lift = leg && (frame == 1 && x < 12 || frame == 2 && x >= 12);
                let reach = frame == 3 && y < feet - 5;
                let destination_x = if reach {
                    x.saturating_sub(1).max(1)
                } else if lift {
                    if x < 12 { x + 1 } else { x - 1 }
                } else {
                    x
                };
                let destination_y = if lift {
                    y.saturating_sub(1)
                } else if reach {
                    y + 1
                } else {
                    y
                };
                pose.rect(destination_x, destination_y, 1, 1, color);
            }
            images.add(pose.outlined().texture())
        })
    }
    fn outlined(mut self) -> Self {
        let original = self.data.clone();
        let feet = original.iter().rposition(|&v| v != 0).unwrap() / self.width;
        self.rect(5, feet - 1, 15, 1, CONTACT_SHADOW);
        self.rect(3, feet, 19, 2, CONTACT_SHADOW);
        self.rect(6, feet + 2, 13, 1, CONTACT_SHADOW);
        for (index, pixel) in original.iter().enumerate() {
            if *pixel != 0 {
                for adjacent in [index - self.width, index + self.width, index - 1, index + 1] {
                    if original[adjacent] == 0 {
                        self.data[adjacent] = 0x070b12;
                    }
                }
            }
        }
        self
    }
}

fn survivor(index: usize, armed: bool) -> Pixels {
    let (gear, head) = [
        (
            [0xc8d974, 0x7c9143, 0x3e502d, 0xffcd8e, 0xad5d39],
            "..111111.
.11222221
112212022
122233000
2333333333
.30544404
.03544445
..055445.",
        ),
        (
            [0xfff9d9, 0xb7cec4, 0xd13029, 0xcb8153, 0x7a4134],
            "5555.....
500055555
5005000005
.500000005
..0055044
..0504404
..0054445
...05544.",
        ),
        (
            [0xffd332, 0xf18919, 0xab481a, 0xf9ba82, 0x994938],
            "...11111
..1121121
.112211122
.222222222
11111111111
..0554404
..0504445
...500500
....0000",
        ),
        (
            [0xff7445, 0xd02021, 0x652028, 0xffc483, 0xaa543c],
            "55..55555
.055500005
.505555000
2222111222
2.0205544
..0504404
..0544445
...05544.",
        ),
        (
            [0x77f9cd, 0x2a9989, 0x135154, 0xbc774c, 0x7a453b],
            "...111111
..12222221
.1222333222
.122300000
122300554
123305505
123300445
233330000
223333300",
        ),
        (
            [0xf0f1df, 0xa9c7c8, 0x813ca0, 0xffbb92, 0x9d533f],
            "1111.11111
12221200200
12221101010
.22222222
..2204444
..2104404
..22400003
...3033303
....30000",
        ),
    ][index];
    let [light, mid, dark, skin, shade] = gear;
    let palette = [
        0x12131b, light, mid, dark, skin, shade, 0x47515a, 0x364036, 0xb9ccd2, 0x8c9a75,
    ];
    let mut body = Pixels::new(24, 24);
    body.stamp(
        3,
        10,
        "..333222203
.31120222203
322223633303
323333063303
33.20200360
...30660003
..7797037777
..9777..7977
..770...7606
.0600....000
.60000...66000
.00000...00000",
        &palette,
    );
    body.stamp(5, 2, head, &palette);
    if armed {
        body.stamp(
            6,
            11,
            ".111..8888666.6
12222066666000006
22235000000006000
.330544506055
..00000.66",
            &palette,
        );
    } else {
        body.stamp(
            6,
            11,
            ".111..\n122220..0445\n22235000000\n.33054450\n..00000",
            &palette,
        );
    }
    match index {
        0 => body.stamp(3, 10, ".991\n9793\n7793\n3333\n7793\n7773", &palette),
        1 => body.stamp(2, 11, ".333.\n33133\n31113\n33133\n33333", &palette),
        2 => body.stamp(4, 14, "09160\n91991\n90660\n..60", &palette),
        3 => body.stamp(2, 6, ".222\n22..\n2.2.\n..32", &palette),
        4 => body.stamp(
            2,
            9,
            "...222\n..1212\n.1223.\n1223..\n223...\n33....\n3.....",
            &palette,
        ),
        5 => body.stamp(
            3,
            11,
            "000\n313\n212\n212\n000",
            &[0x10121c, 0xe9ff69, 0x63d810, 0x94c495],
        ),
        _ => unreachable!(),
    }
    body
}

fn enemy(colors: [u32; 4], shape: &str) -> Pixels {
    let mut body = Pixels::new(24, 24);
    let [light, mid, dark, special] = colors;
    let palette = [
        0x21171f, light, mid, dark, special, 0xffee81, 0x991e27, 0xff5241, 0xe9ddbb, 0x434956,
    ];
    let width = shape.lines().map(str::len).max().unwrap();
    body.stamp(
        (24 - width) / 2,
        (24 - shape.lines().count()) / 2,
        shape,
        &palette,
    );
    body
}

const ENEMIES: &[(&str, [u32; 4], &str)] = &[
    (
        "walker",
        [0xe4dbac, 0x968971, 0x47424a, 0x96948b],
        "......3333
.....311112
.....1121122
.....5003122
.....1221123
.....0660224444
.....26623344142
..111.0334443142
.122224444333114
22..22334336622
2.....344330.12
......99933..22
......93399..221
.....939.393.2.2
.....993..33
.....33...93
....13....99
...333...333",
    ),
    (
        "runner",
        [0xe8b885, 0x9d5445, 0x5a3430, 0xf5b61d],
        "....33333
...3111122
...1102112
...5022112...11
...12602244411123
...060344444...23
....023444342...2
.....4444434....22
..1122444344.....2
.11123..4443
23....999990
2....9993399
.....12...999...99
.....23....112223
......22....2333
......23
....3333",
    ),
    (
        "crawler",
        [0xe7bc8e, 0x9e5044, 0x532f36, 0x679393],
        "....3333...144443366662
...1121121144663339939
...100211122443339...3
...5021113213211222
..22060322..222..112
..2206603....222..2.2
..12........2223
.122.....22113
112.2...11122
2.2....2.2.2",
    ),
    (
        "explosive",
        [0xe7af77, 0xa65339, 0x66382e, 0xff9323],
        "......22222
.....1111122
....11002112
....50005122
....120662222
..11120602211122
.1122112212211122
11223114112122112
12204444442443212
22.45554444544322
22.55444445554312
22.44444554444222
22.34445544443322
.2..33444444332.2
....9333333399
....9912..9922
....212....211
....222....222
..33222...33222",
    ),
    (
        "spitter",
        [0xd6c193, 0x867653, 0x524836, 0xc0fd36],
        "........222222
.......21112222
..11111124441222
.111221244544122
.5502113445443212
.2026623344432212
.066023..33223222
.04432...22323.22
44..22...2233..22
4..22..12223..22
4..21..223....22
...22...22...122
..122...12..12.2
.22.2...22.22
.2......22..2
......3323",
    ),
    (
        "armored",
        [0x99b1c4, 0x414d60, 0x22283a, 0x788466],
        ".....111111
....14444442
....44444444
...111122244
...333333333
....55000530
....8886663
.111223333222111
.122222112222222
.223330000332222
.223322222233333
.212320202023212
.323344444443323
.686300000003668
.666244433442666
...24444.34442
...2222..22222
...444....444
...333....333
.22233...22233",
    ),
    (
        "stalker",
        [0xe698be, 0x974d77, 0x552949, 0xff325e],
        "...........11
...........121
.......11.21222
......1112112121
.....121222232212
...112222344232221
...1222122323322221
.1123223.12233..3221
1550112..21122....22
2066023..221.23...22
.0663...112..333...2
..23..112..222...122
......222...332..2.2
.....222.2...32.2..2
....2.22.2..233
....2.2.....33",
    ),
    (
        "colossus",
        [0xf1c394, 0xb5745f, 0x713b3a, 0x674e49],
        "......111111111
....11111222111122
..11221121112221112
.1112122222212211112
112221111122222211122
111221100121122122112
122115005122122122222
222122066222222361122
111233606223333262112
1223.3323333444.22212
122..4444444444..2112
222..4433333344..2222
112..4433...443..1112
223.2222....2222.2223
....333......333
..23333.....23333",
    ),
    (
        "executioner",
        [0xb6c5c6, 0x7a4347, 0x542b33, 0xf3861e],
        ".........111111
........19999993
........19191993
........19191993
........19191993
....777632999932311
...76666323333323199
..762222234444443299
..662226644444444222
.7666233444344443122
.62223.3444444443.22
.19999.0009919000.22
.99999.9944444499.33
..99...3444646443.22
111111.3444666443
949499.3444..4443
494949..99...999
999999..99...999
.......333...333
.....99933..99993",
    ),
    (
        "abomination",
        [0xe7a59a, 0xb75b63, 0x732d45, 0xff341d],
        "..2222...11....2222
.22..12115112222..22
.2....122422212.2..22
.....112212111221...2
..21111221245221222
.2111221122442122112
.12222311222226122221
22.221005121111122.22
2.2212500121245122..2
..22220602111441221..2
.224420602221222321
.245421033322233322
.1244212666222223.22
..22321236622122...2
..222321266222223
.2223.32222233222
.212..22233..3222
.223..2233....2222
...2222233...222222",
    ),
];

fn factory(sector: usize, center: [f32; 2]) -> Pixels {
    let mut floor = Pixels::new(420, 175);
    let mut noise = 123u32 + 617 * sector as u32;
    let mut sample = |limit: u32| {
        noise = noise.wrapping_mul(1664525).wrapping_add(1013904223);
        (noise >> 8) % limit
    };
    for y in (0..175).step_by(25) {
        for x in (0..420).step_by(35) {
            let tone = sample(14) * 0x010101;
            floor.rect(x, y, 35, 25, 0x0b171d);
            floor.rect(x + 1, y + 1, 34, 24, 0x30424a + tone);
            floor.rect(x + 2, y + 2, 33, 23, 0x1a292e + tone);
            floor.rect(x + 2, y + 24, 33, 1, 0x122028 + tone);
            for dx in [3, 31] {
                for dy in [3, 21] {
                    floor.rect(x + dx, y + dy, 2, 2, 0x0d1c21);
                    floor.rect(x + dx, y + dy, 1, 1, 0x475759);
                }
            }
            for _ in 0..28 {
                let shade = 0x152426 + sample(19) * 0x010101;
                floor.rect(
                    x + 2 + sample(29) as usize,
                    y + 2 + sample(22) as usize,
                    1 + sample(4) as usize,
                    1,
                    shade,
                );
            }
        }
    }
    if sector == 4 {
        floor.stamp(
            200,
            81,
            "0111110..11111111
1100011..00000111
11...11......111.
11...11.....111..
11...11....111...
11...11...111....
11...11...11.....
11...11...11.....
1100011...11.....
0111110...11.....",
            &[0x27383c, 0x435251],
        );
    }
    for x in [37, 350] {
        for y in [27, 127] {
            floor.rect(x, y, 31, 21, 0x4f5c5d);
            floor.rect(x + 1, y + 1, 30, 20, 0x0e1418);
            for k in (3..29).step_by(4) {
                floor.rect(x + k, y + 2, 2, 17, 0x2f454c);
                floor.rect(x + k, y + 2, 1, 14, 0x3b5056);
            }
        }
    }
    for (x, y) in [(80, 122), (254, 25), (322, 70)] {
        for _ in 0..33 {
            let offset = sample(25) as usize;
            let shade = [0x42242a, 0x4e2026, 0x32191c, 0x351c21][sample(4) as usize];
            floor.rect(
                x + offset,
                y + (offset / 2) + sample(8) as usize,
                1 + sample(4) as usize,
                1,
                shade,
            );
        }
    }
    if sector == 4 {
        decorate_rooms(&mut floor);
    } else {
        decorate_sector(&mut floor, sector);
    }
    for y in [12, 158] {
        if (y == 12 && center[1] <= 0.) || (y == 158 && center[1] >= 0.) {
            continue;
        }
        for x in [18, 126, 234, 342] {
            floor.rect(x - 1, y - 1, 62, 7, 0x111719);
            for dy in 0..5 {
                for dx in 0..60 {
                    if (dx + dy) % 12 < 6 && sample(13) != 0 {
                        floor.rect(x + dx, y + dy, 1, 1, 0x996a24 + sample(35) * 0x010100);
                    }
                }
            }
        }
    }
    for y in [0, 165] {
        if (y == 0 && center[1] <= 0.) || (y == 165 && center[1] >= 0.) {
            continue;
        }
        floor.rect(0, y, 420, 10, 0x0a121a);
        for x in (0..420).step_by(20) {
            floor.rect(x + 1, y + 1, 18, 8, 0x2d4248);
            floor.rect(x + 2, y + 1, 16, 1, 0x4c5b59);
            floor.rect(x + 3, y + 3, 14, 5, 0x142026);
        }
        for x in [78, 294] {
            floor.rect(x, y, 48, 10, 0x060f12);
            floor.rect(x, y + 2, 48, 6, 0x4a3020);
            floor.rect(x + 1, y + 3, 46, 3, 0x865231);
            floor.rect(x + 2, y + 3, 44, 1, 0xd19152);
            for clamp in [x + 4, x + 38] {
                floor.rect(clamp, y + 1, 6, 8, 0x172024);
                floor.rect(clamp + 1, y + 2, 4, 5, 0x495961);
                floor.rect(clamp + 1, y + 2, 4, 1, 0x879390);
            }
        }
    }
    for (x, tint) in [(0, 0x16878a), (408, 0xa03729)] {
        if (x == 0 && center[0] >= 0.) || (x == 408 && center[0] <= 0.) {
            continue;
        }
        floor.rect(x, 0, 12, 175, 0x0a1218);
        floor.rect(x + 2, 0, 8, 175, 0x172933);
        floor.rect(x + 3, 0, 6, 175, tint);
        floor.rect(x + 4, 0, 2, 175, 0x80908c);
        for y in (5..175).step_by(35) {
            floor.rect(x, y, 12, 7, 0x09131b);
            floor.rect(x + 1, y + 1, 10, 4, 0x394951);
            floor.rect(x + 2, y + 1, 6, 2, 0x687477);
        }
    }

    for (x, y, cold) in [
        (27, 72, true),
        (392, 104, false),
        (106, 147, true),
        (314, 28, false),
    ] {
        let (lamp, edge) = if cold {
            (0xbfffff, 0x04acaa)
        } else {
            (0xffdcc3, 0xeb262a)
        };
        floor.rect(x - 8, y - 5, 17, 11, 0x081215);
        floor.rect(x - 7, y - 4, 15, 8, 0x444143);
        floor.rect(x - 6, y - 3, 13, 6, edge);
        floor.rect(x - 5, y - 2, 11, 3, lamp);
        for py in 0..175usize {
            for px in 0..420usize {
                let d = px.abs_diff(x).pow(2) + py.abs_diff(y).pow(2);
                if d > 6400 {
                    continue;
                }
                let reflection = if py > y + 6 && px.abs_diff(x) < 14 && sample(4) == 0 {
                    21000 / (350 + d)
                } else {
                    0
                };
                let glow = (35_000 / (240 + d) + sample(4) as usize + reflection) as u32;
                let rgb = &mut floor.data[py * 420 + px];
                let [_, r, g, b] = rgb.to_be_bytes();
                let add = if cold {
                    [0, glow, glow]
                } else {
                    [glow, glow / 12, 0]
                };
                *rgb = u32::from_be_bytes([
                    0,
                    r.saturating_add(add[0] as u8),
                    g.saturating_add(add[1] as u8),
                    b.saturating_add(add[2] as u8),
                ]);
            }
        }
    }
    for wall in crate::game::world::walls() {
        let point = [wall.center[0] - center[0], wall.center[1] - center[1]];
        if point[0].abs() < 420. && point[1].abs() < 175. {
            bulkhead(&mut floor, point, wall.half);
        }
    }
    floor
}

fn bulkhead(floor: &mut Pixels, [x, y]: [f32; 2], [half_width, half_height]: [f32; 2]) {
    let left = ((420. + x - half_width) / 2.).round() as usize;
    let top = ((175. - y - half_height) / 2.).round() as usize;
    let width = half_width as usize;
    let height = half_height as usize;
    let horizontal = width > height;
    let length = width.max(height);
    let thickness = width.min(height);
    let mut stripe = |u: usize, v: usize, w: usize, h: usize, color| {
        let (x, y, w, h) = if horizontal {
            (left + u, top + v, w, h)
        } else {
            (left + v, top + u, h, w)
        };
        if x < floor.width && y < floor.height {
            floor.rect(x, y, w.min(floor.width - x), h.min(floor.height - y), color);
        }
    };
    stripe(0, 0, length, thickness + 2, 0x080e16);
    stripe(1, 1, length - 2, thickness - 2, 0x45535e);
    stripe(1, 1, length - 2, 1, 0x9fa598);
    stripe(1, 3, length - 2, 2, 0x242d36);
    stripe(1, 5, length - 2, 1, 0x555354);
    for u in (3..length - 6).step_by(12) {
        stripe(u, 0, 4, 7, 0x111c24);
        stripe(u, 1, 3, 4, 0x67737a);
        stripe(u, 1, 3, 1, 0xacbbad);
        stripe(u + 1, 3, 1, 1, 0x2d3c47);
    }
    for end in [0, length - 10] {
        stripe(end, 0, 10, 7, 0x101620);
        for i in 0..4 {
            stripe(end + 1 + i, 4 - i, 2, 1, 0xf4ae36);
            stripe(end + 5 + i, 4 - i, 2, 1, 0xcb6d22);
        }
    }
    let center = length / 2;
    stripe(center - 7, 0, 14, 7, 0x0d161a);
    stripe(center - 6, 1, 12, 4, 0x855025);
    stripe(center - 5, 2, 10, 2, 0xffbc44);
    stripe(center - 4, 2, 8, 1, 0xffefa7);
}

fn decorate_rooms(floor: &mut Pixels) {
    for y in 10..165 {
        for x in 12..408 {
            let (r, g, b) = if (168..252).contains(&x) {
                (70, 92, 106)
            } else if !(95..325).contains(&x) {
                if (x < 95) == (y < 87) {
                    (115, 72, 68)
                } else {
                    (58, 96, 89)
                }
            } else {
                (84, 86, 97)
            };
            let pixel = &mut floor.data[y * 420 + x];
            let [_, red, green, blue] = pixel.to_be_bytes();
            let shade = |v: u8, percentage: u32| (v as u32 * percentage / 100).min(255);
            *pixel = shade(red, r) << 16 | shade(green, g) << 8 | shade(blue, b);
        }
    }
    for x in [173, 244] {
        for y in (18..154).step_by(12) {
            floor.rect(x, y, 2, 9, 0x735529);
            floor.rect(x, y, 1, 7, 0x9e7840);
        }
    }
    for y in [60, 113] {
        for x in (105..314).step_by(16) {
            if !(165..255).contains(&x) {
                floor.rect(x, y, 9, 1, 0x73664a);
            }
        }
    }
    for (x, y) in [(44, 61), (359, 105)] {
        floor.rect(x, y, 15, 3, 0x763439);
        floor.rect(x + 6, y - 6, 3, 15, 0x763439);
        floor.rect(x + 1, y + 1, 13, 1, 0xc36e50);
        floor.rect(x + 7, y - 5, 1, 13, 0xc36e50);
    }
    for (x, y) in [(48, 104), (359, 55)] {
        floor.stamp(
            x,
            y,
            ".....1.....
....121....
....121....
...12221...
...10001...
..1200021..
..1200021..
.122222221.
.122000221.
12222222221
11111111111",
            &[0x202025, 0xb79038, 0x665329],
        );
    }
    for x in [20, 384] {
        for y in [22, 118] {
            floor.rect(x, y, 13, 35, 0x0f1c20);
            floor.rect(x + 1, y + 1, 11, 33, 0x445057);
            floor.rect(x + 2, y + 2, 9, 31, 0x182429);
            for k in (3..31).step_by(4) {
                floor.rect(x + 3, y + k, 7, 2, 0x080f12);
                floor.rect(x + 3, y + k + 2, 7, 1, 0x3c5054);
            }
        }
    }
    for x in [110, 266] {
        for y in [11, 144] {
            let warning = x > 200;
            floor.rect(x, y, 43, 18, 0x0c151c);
            floor.rect(x + 1, y + 1, 41, 16, 0x3a474c);
            floor.rect(x + 3, y + 3, 37, 13, 0x101d24);
            for k in [4, 13, 22, 31] {
                floor.rect(x + k, y + 4, 8, 11, 0x283337);
                floor.rect(x + k, y + 4, 8, 1, 0x4a5a58);
                floor.rect(
                    x + k + 1,
                    y + 12,
                    6,
                    2,
                    if warning { 0xa34a24 } else { 0x156862 },
                );
            }
        }
    }
    for (x, y, light) in [
        (124, 14, [15, 208, 205]),
        (280, 14, [255, 113, 18]),
        (124, 147, [15, 208, 205]),
        (280, 147, [255, 113, 18]),
    ] {
        floor.rect(x - 2, y - 1, 19, 5, 0x152126);
        floor.rect(
            x,
            y,
            15,
            3,
            u32::from_be_bytes([0, light[0], light[1], light[2]]),
        );
        floor.rect(x + 1, y + 1, 13, 1, 0xfff6c8);
        for py in 0..175usize {
            for px in x - 30..x + 44 {
                let d = px.abs_diff(x + 7).pow(2) + py.abs_diff(y).pow(2);
                if d > 1200 {
                    continue;
                }
                let rgb = &mut floor.data[py * 420 + px];
                let mut bytes = rgb.to_be_bytes();
                for channel in 0..3 {
                    bytes[channel + 1] = bytes[channel + 1]
                        .saturating_add((light[channel] as usize * 60 / (122 + d)) as u8);
                }
                *rgb = u32::from_be_bytes(bytes);
            }
        }
    }
}

fn decorate_sector(floor: &mut Pixels, sector: usize) {
    let accents: [u32; 9] = [
        0x77c2f7, 0xeabb54, 0xf6623c, 0x8dc850, 0x40cbbb, 0xf29432, 0x61d4ca, 0x3b9dda, 0xc592ea,
    ];
    let accent = accents[sector];
    let shade = (accent & 0xfcfcfc) >> 2;
    let paint = (accent & 0xfefefe) >> 1;
    for pixel in &mut floor.data {
        *pixel = ((*pixel & 0xfcfcfc) >> 2) * 3 + ((accent & 0xf0f0f0) >> 4);
    }
    for y in [31, 143] {
        for x in (25..395).step_by(22) {
            floor.rect(x, y, 15, 1, paint);
            floor.rect(x, y + 2, 15, 1, shade);
        }
    }
    for x in [89, 321] {
        for y in [16, 153] {
            floor.rect(x - 1, y - 1, 15, 6, 0x0e161a);
            floor.rect(x, y, 13, 4, shade);
            floor.rect(x + 1, y + 1, 11, 2, accent);
            floor.rect(x + 3, y + 1, 7, 1, 0xf2fafd);
        }
    }
    match sector {
        0 | 5 | 7 => {
            for x in [103, 315] {
                for y in [56, 117] {
                    for dy in -18_i32..=18 {
                        for dx in -18_i32..=18 {
                            let d = dx * dx + dy * dy;
                            let color = match d {
                                267..=324 => paint,
                                225..=266 => 0x0b151b,
                                0..=16 => paint,
                                17..=224 if (dx + dy * sector as i32) % 5 == 0 => shade,
                                17..=224 => 0x101922,
                                _ => continue,
                            };
                            floor.rect((x + dx) as usize, (y + dy) as usize, 1, 1, color);
                        }
                    }
                }
            }
        }
        1 | 2 => {
            for y in [62, 110] {
                floor.rect(17, y, 386, 4, 0x11191b);
                floor.rect(17, y + 1, 386, 1, paint);
                for x in (19..391).step_by(12) {
                    floor.rect(x, y, 2, 4, 0x3c4547);
                }
            }
            for x in [110, 124, 138, 276, 290, 304] {
                for dy in 0_usize..15 {
                    floor.rect(x + dy.abs_diff(7), 80 + dy, 4, 1, paint);
                }
            }
        }
        _ => {
            for x in [76, 328] {
                for y in [47, 111] {
                    if sector == 6 {
                        floor.rect(x, y + 6, 17, 5, 0x9b3836);
                        floor.rect(x + 6, y, 5, 17, 0x9b3836);
                        floor.rect(x, y + 6, 17, 1, 0xd17459);
                    } else {
                        for dy in 0..14 {
                            floor.rect(x + 7 - dy / 2, y + dy, 2, 1, paint);
                            floor.rect(x + 7 + dy / 2, y + dy, 2, 1, paint);
                        }
                        floor.rect(x, y + 14, 16, 2, paint);
                        floor.rect(x + 7, y + 6, 2, 4, paint);
                        floor.rect(x + 7, y + 11, 2, 2, paint);
                    }
                }
            }
        }
    }
    let rows = [
        [14, 17, 17, 31, 17, 17, 17],
        [30, 17, 17, 30, 17, 17, 30],
        [15, 16, 16, 16, 16, 16, 15],
    ];
    let columns = [
        [4, 12, 4, 4, 4, 4, 14],
        [14, 17, 1, 2, 4, 8, 31],
        [30, 1, 1, 14, 1, 1, 30],
    ];
    for (x, glyph) in [(193, rows[sector / 3]), (212, columns[sector % 3])] {
        for (y, bits) in glyph.into_iter().enumerate() {
            for i in 0..5 {
                if bits & (16 >> i) != 0 {
                    floor.rect(x + i * 3, 77 + y * 3, 3, 3, paint);
                }
            }
        }
    }
}
