use super::*;

const INK: u32 = 0x0b141c;
const STEEL: u32 = 0x56646c;
const EDGE: u32 = 0xc8d2c5;
const WOOD: u32 = 0xaa5a31;
const SAND: u32 = 0xb39554;

pub(super) fn weapons(images: &mut Assets<Image>) -> HashMap<String, Handle<Image>> {
    [
        ("glock_17", 13, STEEL),
        ("m1911", 15, WOOD),
        ("desert_eagle", 17, SAND),
        ("mp5", 21, STEEL),
        ("uzi", 16, STEEL),
        ("p90", 20, SAND),
        ("ak_47", 26, WOOD),
        ("m4a1", 27, STEEL),
        ("famas", 24, STEEL),
        ("remington_870", 29, WOOD),
        ("spas_12", 27, STEEL),
        ("aa_12", 24, SAND),
        ("m249", 29, SAND),
        ("rpk", 30, WOOD),
        ("dragunov", 30, WOOD),
        ("barrett_m82", 32, STEEL),
        ("m79", 22, WOOD),
        ("minigun", 28, STEEL),
        ("knife", 14, STEEL),
        ("bat", 28, WOOD),
        ("machete", 23, EDGE),
        ("axe", 24, WOOD),
        ("chainsaw", 27, 0xe88824),
    ]
    .into_iter()
    .map(|(id, length, tint)| {
        let mut p = Pixels::new(32, 12);
        let x = (32 - length) / 2;
        let end = x + length;
        match id {
            "knife" | "bat" | "machete" | "axe" => {
                p.rect(x, 5, length, 4, INK);
                p.rect(x + 1, 6, length - 2, 2, WOOD);
                p.rect(x + 2, 6, 4, 2, STEEL);
                if id == "axe" {
                    p.stamp(
                        end - 6,
                        1,
                        "01110.\n.1111.\n.0220.\n.0220.\n.0110.\n011110\n011110\n011110\n022220",
                        &[INK, STEEL, EDGE],
                    );
                } else {
                    p.rect(x + 6, 4, length - 7, 4, tint);
                    p.rect(
                        x + 6,
                        4,
                        length - 7,
                        1,
                        if id == "bat" { SAND } else { EDGE },
                    );
                    p.rect(x + 5, 4, 1, 6, INK);
                }
            }
            "chainsaw" => {
                p.rect(x + 9, 4, 18, 5, INK);
                p.rect(x + 9, 5, 17, 3, EDGE);
                for i in (12..26).step_by(2) {
                    p.rect(x + i, 6, 1, 1, STEEL);
                }
                p.rect(x, 2, 12, 8, INK);
                p.rect(x + 1, 3, 10, 6, tint);
                p.rect(x + 2, 4, 5, 3, STEEL);
                p.rect(x + 9, 0, 1, 10, INK);
            }
            "glock_17" | "m1911" | "desert_eagle" => {
                p.rect(x, 2, length, 5, INK);
                p.rect(
                    x + 1,
                    3,
                    length - 2,
                    2,
                    if id == "m1911" { EDGE } else { tint },
                );
                p.rect(x + 1, 6, 5, 6, INK);
                p.rect(x + 2, 7, 3, 4, tint);
                p.rect(x + 6, 8, 3, 1, STEEL);
                p.rect(x + length - 3, 1, 2, 1, EDGE);
            }
            _ => {
                let receiver = x + length / 3;
                p.rect(x, 4, length, 3, INK);
                p.rect(x, 4, receiver - x, 5, INK);
                p.rect(x + 1, 5, receiver - x - 1, 3, tint);
                p.rect(receiver, 3, 8, 5, INK);
                p.rect(receiver + 1, 4, 6, 3, STEEL);
                p.rect(receiver + 1, 4, 5, 1, EDGE);
                p.rect(receiver, 7, 3, 4, INK);
                p.rect(receiver + 1, 7, 1, 3, tint);
                p.rect(receiver + 8, 5, end - receiver - 9, 1, STEEL);
                match id {
                    "minigun" => {
                        for y in [3, 6, 9] {
                            p.rect(receiver + 4, y, 14, 2, STEEL);
                        }
                        for i in [9, 15] {
                            p.rect(receiver + i, 3, 2, 8, INK);
                        }
                    }
                    "remington_870" | "spas_12" => {
                        p.rect(receiver + 7, 6, 7, 3, tint);
                        p.rect(receiver + 8, 6, 5, 1, SAND);
                        if id == "spas_12" {
                            p.rect(x, 2, 17, 1, EDGE);
                        }
                    }
                    "m79" => {
                        p.rect(receiver + 6, 2, 9, 7, INK);
                        p.rect(receiver + 6, 3, 8, 4, STEEL);
                        p.rect(end - 2, 3, 1, 4, EDGE);
                    }
                    _ => {
                        let heavy = matches!(id, "m249" | "aa_12" | "rpk");
                        let mag = if heavy { 6 } else { 3 };
                        let at = if matches!(id, "famas" | "p90") {
                            receiver - 4
                        } else {
                            receiver + 4
                        };
                        p.rect(at, 7, mag, 5, INK);
                        p.rect(at + 1, 8, mag - 1, 3, tint);
                        if matches!(id, "ak_47" | "rpk") {
                            p.rect(at + 2, 10, mag, 2, STEEL);
                        }
                        if matches!(id, "dragunov" | "barrett_m82") {
                            p.rect(receiver, 0, 9, 3, INK);
                            p.rect(receiver + 1, 1, 7, 1, EDGE);
                            p.rect(receiver + 8, 0, 1, 3, 0xf76945);
                            p.rect(end - 3, 3, 3, 5, STEEL);
                        } else if matches!(id, "famas" | "m4a1" | "p90") {
                            p.rect(receiver, 1, 8, 1, EDGE);
                            for dx in [0, 7] {
                                p.rect(receiver + dx, 2, 1, 2, INK);
                            }
                        }
                        let grip = receiver + 8;
                        if end > grip + 3 {
                            p.rect(grip, 4, end - grip - 3, 3, tint);
                        }
                    }
                }
            }
        }
        (id.to_owned(), images.add(p.texture()))
    })
    .collect()
}

pub(super) fn items(images: &mut Assets<Image>) -> HashMap<String, Handle<Image>> {
    [
        ("medkit",0xd43635,"..000000..\n.01111110.\n0111221110\n0111221110\n0122222210\n0122222210\n0111221110\n0111221110\n.00000000."),
        ("plate",0x568bbc,"..022220..\n.02111120.\n.02111110.\n.01111110.\n.01111110.\n.01111110.\n..011110..\n...0110...\n....00...."),
        ("frag",0x96af43,"....22220.\n...000.20.\n..01110.2.\n.0210110..\n.0100010..\n.0110110..\n.0100010..\n..01110...\n...000...."),
        ("ammo",0x9ac63c,".2..2..2..\n.2..2..2..\n0110110110\n0110110110\n0110110110\n0000000000\n0111111110\n0111221110\n0000000000"),
        ("powerup",0xb361ee,"...01110..\n..0112110.\n.011221110\n.012211110\n.012222210\n.011112210\n.011122110\n..0122110.\n...01110.."),
    ].into_iter().map(|(id,tint,pattern)|{
        let mut p=Pixels::new(16,16);
        p.stamp(3,3,pattern,&[INK,tint,0xfff1bb]);
        (id.to_owned(),images.add(p.texture()))
    }).collect()
}
