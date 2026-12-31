//! Twelve kinds of 2D game, one screen each, all from code: `cargo run --release --example game_looks -- <out dir>`.
//! Each one has its own camera, palette, line and interface. See references/styles.md.
use game_kit::{pen::{shade, Pen}, px::{bayer, rnd, Px}, rig::{self, Act, Look, LOOK, VIEWS}, scene::{ink, mix, plain, View, DAY}};
use std::f32::consts::{PI, TAU};
use tiny_skia::{Pixmap, PixmapPaint, Transform};

const HERO: [&str; 16] = [
    "....kkkk....", "...krrrrk...", "..krrrrrrk..", "..kRRRRRRk..", "..kssksksk..", "..kssksksk..", "...kssssk...", ".kkyyyyyykk.",
    "k.kbbbbbbk.k", "kskbbbbbbksk", ".kkBbbbbBkk.", "..kBBBBBBk..", "..kpppkppk..", "..kppkkppk..", ".kwwwk.kwwk.", ".kkkk...kkk.",
];
const HERO_PAL: [(char, u32); 9] = [('k', 0x2a1f3d), ('r', 0xe2502f), ('R', 0xa93a2c), ('s', 0xf6c79a), ('y', 0xffd257), ('b', 0x3f86c9), ('B', 0x2c5f9a), ('p', 0x5b4a78), ('w', 0x8d5233)];
const HEART: [&str; 6] = [".kk.kk.", "krrkrrk", "krwrrrk", ".krrrk.", "..krk..", "...k..."];

/// Side view, 16 px tiles, two parallax layers.
fn platformer() -> Pixmap {
    let mut p = Px::new(320, 180, 0);
    p.sky(0, 150, &[0x4f9fe0, 0x6fbdea, 0x98d8ee, 0xc6efe6, 0xf5f3cf]);
    for (x, y, r) in [(48., 40., 13.), (64., 36., 17.), (82., 42., 12.), (222., 28., 10.), (236., 24., 14.), (252., 30., 10.)] { p.orb(x, y, r, r * 0.7, &[0xb9dcef, 0xe2f3f7, 0xffffff], 0., 0.2); }
    for i in 0..7 { p.orb(i as f32 * 56. - 6., 150., 44., 62. + (i * 37 % 29) as f32, &[0x5aa5b8, 0x74bcc0, 0x93d0c4], 0., 0.35); }
    for i in 0..11 { p.orb(i as f32 * 33. + 6., 146., 23., 30. + (i * 53 % 17) as f32, &[0x2f7d6a, 0x3f9c72, 0x5db877], 0.12, 0.2); }
    let solid = |x: i32, y: i32| -> bool { let h = match x { 0..=5 => 8, 6..=8 => 9, 9 | 10 => 99, 11..=15 => 9, 16..=19 => 7, _ => 99 }; y >= h || (y == 5 && (7..=10).contains(&x)) || (y == 3 && (12..=14).contains(&x)) };
    for y in 0..12 { for x in 0..20 {
        if !solid(x, y) { continue; }
        let (a, b) = (x * 16, y * 16);
        let top = !solid(x, y - 1);
        for j in 0..16 { for i in 0..16 {
            let r = rnd((a + i) / 2, (b + j) / 2, 1);
            let mut c = if r > 0.86 { 0xc98a54 } else if r < 0.14 { 0x7f4a34 } else { 0xa3653f };
            let edge = (i == 0 && !solid(x - 1, y)) || (i == 15 && !solid(x + 1, y)) || (j == 15 && !solid(x, y + 1) && y < 11);
            if edge { c = 0x4a2a2c; }
            let grass = 4 + (rnd(a + i, 0, 2) * 4.) as i32;
            if top && j < grass { c = if j == 0 { 0xb6e35c } else if j < 3 { 0x74c043 } else { 0x3f8f3f }; }
            if top && j == grass { c = 0x5d3630; }
            p.set(a + i, b + j, c);
        } }
        if top && rnd(x, y, 7) > 0.6 { for k in 0..3 { p.line((a + 5 + k * 2, b - 1), (a + 4 + k * 3, b - 4), 0x74c043); } }
    } }
    let coin = |p: &mut Px, x: i32, y: i32| { p.orb(x as f32, y as f32, 4.6, 5.4, &[0x8a4a1c], 0., 0.); p.orb(x as f32, y as f32, 3.6, 4.4, &[0xe09a2a, 0xffd23f, 0xfff3a0], 0., 0.); p.rect(x - 1, y - 2, 1, 4, 0xb8721e); };
    for (x, y) in [(120, 62), (136, 56), (152, 56), (168, 62), (200, 38), (216, 34), (232, 38)] { coin(&mut p, x, y); }
    for i in 0..5 { let x = 145 + i * 7; for k in 0..7 { p.rect(x + k / 2, 179 - k * 2, 7 - k, 2, if k > 3 { 0xf3f6fb } else { 0x8b98b3 }); } }
    // a slime, squashed just before it hops
    p.orb(202., 139., 10., 7.6, &[0x4a1d4f], 0., 0.); p.orb(202., 139., 9., 6.6, &[0x8c3f99, 0xc25fc4, 0xf09be0], 0., 0.1); p.rect(197, 137, 2, 3, 0x2a1f3d); p.rect(203, 137, 2, 3, 0x2a1f3d);
    p.rect(296, 56, 2, 56, 0xe8e0d0); for i in 0..14 { p.rect(281 + i, 58 + i / 3, 1, 12 - i / 3, if i % 4 < 2 { 0xe2502f } else { 0xc23f28 }); }
    p.rect(286, 108, 22, 4, 0x8b98b3);
    p.sprite(92, 60, &HERO, &HERO_PAL, false);
    for (x, y) in [(84, 86), (78, 93), (87, 95)] { p.orb(x as f32, y as f32, 3., 2.4, &[0xf5f3cf], 0., 0.); }
    for i in 0..3 { p.sprite(8 + i * 9, 7, &HEART, &if i < 2 { [('k', 0x2a1f3d), ('r', 0xe8413a), ('w', 0xffc2b0)] } else { [('k', 0x2a1f3d), ('r', 0x4d5a78), ('w', 0x4d5a78)] }, false); }
    coin(&mut p, 268, 10); p.text(277, 9, "X 27", 0x2a1f3d); p.text(276, 8, "X 27", 0xffffff);
    p.text(141, 9, "1-3", 0x2a1f3d); p.text(140, 8, "1-3", 0xffffff);
    p.big(3)
}

/// Seen from above and a little from the front: tops and fronts, no vanishing point.
fn rpg() -> Pixmap {
    let mut p = Px::new(320, 180, 0x6fb04a);
    for y in 0..180 { for x in 0..320 {
        let r = rnd(x / 2, y / 2, 1);
        if r > 0.93 { p.set(x, y, 0x86c558); } else if r < 0.05 { p.set(x, y, 0x5a9a42); }
        // a path and a pond, both with a wavering edge
        let e = (rnd(x / 3, y / 3, 4) - 0.5) * 3.;
        let path = ((y as f32 - 118. - 6. * (x as f32 / 40.).sin()).abs() - 11. + e).min(((x - 104) as f32).abs() - 9. + e + if y < 74 { 99. } else { 0. });
        if path < 0. && !(y > 118 && x < 118 && x > 90 && y > 132) { p.set(x, y, if path > -2. { 0xb58a52 } else if rnd(x / 2, y / 2, 5) > 0.9 { 0xc79d62 } else { 0xdcb878 }); }
        let pond = (((x - 252) as f32 / 50.).powi(2) + ((y - 58) as f32 / 29.).powi(2)).sqrt() * 30. - 30. + e * 0.7;
        if pond < 0. { p.set(x, y, if pond > -2.2 { 0x4a6b3a } else if pond > -4. { 0xbfe9ee } else if (y + (x / 9) % 3) % 9 == 0 && rnd(x / 7, y, 6) > 0.6 { 0x9adbe6 } else { 0x4a9fc9 }); }
    } }
    for i in 0..60 { let (x, y) = ((rnd(i, 0, 8) * 318.) as i32, (rnd(i, 1, 8) * 178.) as i32); if p.get(x, y) == 0x6fb04a { p.line((x, y), (x - 1, y - 3), 0x4a8a3a); p.line((x + 2, y), (x + 3, y - 2), 0x4a8a3a); if i % 3 == 0 { p.rect(x, y - 5, 2, 2, [0xffffff, 0xffd257, 0xf394b4][i as usize / 3 % 3]); } } }
    // house: a front you can enter and a roof you look down on
    let (x, y) = (66, 14);
    p.rect(x + 4, y + 34, 72, 32, 0x3f2a2e); p.rect(x + 5, y + 35, 70, 30, 0xf0dcb4);
    for i in 0..7 { p.rect(x + 5, y + 38 + i * 4, 70, 1, 0xd9bd8b); }
    for r in 0..36 { let a = (r / 7) % 2 * 4; for i in 0..80 { let c = if r == 0 || i == 0 || i == 79 || r == 35 { 0x4a1f26 } else if r % 7 == 0 { 0x8f2f2c } else if (i + a) % 8 == 0 { 0xb0402f } else if r < 14 { 0xe8694a } else { 0xd2523a }; p.set(x + i, y + r, c); } }
    p.rect(x + 31, y + 45, 15, 21, 0x3f2a2e); p.rect(x + 32, y + 46, 13, 20, 0x8a5636); p.rect(x + 42, y + 56, 2, 2, 0xffd257);
    for a in [11, 56] { p.rect(x + a, y + 45, 13, 12, 0x3f2a2e); p.rect(x + a + 1, y + 46, 11, 10, 0x8fd3e8); p.rect(x + a + 6, y + 46, 1, 10, 0x3f2a2e); p.rect(x + a + 1, y + 50, 11, 1, 0x3f2a2e); p.rect(x + a - 1, y + 57, 15, 3, 0x8a5636); }
    p.rect(x + 60, y - 6, 9, 13, 0x3f2a2e); p.rect(x + 61, y - 5, 7, 11, 0x9a8f98);
    let tree = |p: &mut Px, x: f32, y: f32| {
        p.orb(x + 2., y + 2., 14., 4.5, &[0x4f8a3c], 0., 0.);
        p.rect(x as i32 - 3, y as i32 - 10, 7, 12, 0x4a2f2c); p.rect(x as i32 - 2, y as i32 - 10, 4, 11, 0x8d5f3c);
        p.orb(x, y - 21., 15.5, 15., &[0x1f4a35], 0.16, 0.); p.orb(x, y - 21.5, 14., 13.5, &[0x2c6b40, 0x3f8f45, 0x62b04e, 0x93cf62], 0.2, 0.1);
    };
    for (x, y) in [(20., 46.), (42., 72.), (14., 88.), (182., 44.), (170., 84.), (306., 40.), (300., 104.), (214., 106.)] { tree(&mut p, x, y); }
    for i in 0..6 { let x = 122 + i * 9; p.rect(x, 86, 4, 12, 0x4a2f2c); p.rect(x + 1, 87, 2, 10, 0xc99a63); p.rect(x + 3, 89, 7, 2, 0xb0804e); p.rect(x + 3, 93, 7, 2, 0xb0804e); }
    let who = |p: &mut Px, x: i32, y: i32, a: u32, b: u32, flip: bool| { p.orb(x as f32 + 6., y as f32 + 15.5, 7., 2.5, &[0xa98148], 0., 0.); let mut q = HERO_PAL; q[1].1 = a; q[2].1 = shade(a, -0.3); q[5].1 = b; q[6].1 = shade(b, -0.3); p.sprite(x, y, &HERO, &q, flip); };
    who(&mut p, 146, 102, 0xe2502f, 0x3f86c9, false); who(&mut p, 172, 101, 0xe9e2d6, 0x7a5aa8, true);
    p.panel(174, 88, 9, 10, 0xffffff, 0x2a1f3d); p.text(177, 90, "!", 0xe2502f);
    p.panel(8, 136, 304, 38, 0x2b2f55, 0xf3e2c0); p.panel(10, 138, 300, 34, 0x2b2f55, 0x8a7fb0);
    p.panel(14, 142, 28, 26, 0x6f86c9, 0xf3e2c0); p.orb(28., 157., 10., 9., &[0xc98f66, 0xf6c79a], 0., 0.); p.orb(28., 149., 11., 6., &[0xb9b2a6, 0xe9e2d6], 0., 0.); for x in [24, 31] { p.rect(x, 157, 2, 3, 0x2a1f3d); } p.rect(26, 163, 5, 1, 0x8a4a3c);
    p.text(50, 144, "OLD KEEPER", 0xffd257); p.text(50, 153, "THE BRIDGE IS OUT, AND NIGHT IS CLOSE.", 0xffffff); p.text(50, 161, "WILL YOU BRING ME FIVE PLANKS?", 0xffffff); p.text(300, 164, "V", 0xffd257);
    p.big(3)
}

/// Tiles two wide, one high, nothing shrinks with distance.
fn isometric() -> Pixmap {
    let mut p = Pen::new("iso", 480., 270., 2.);
    plain(&mut p);
    p.rect(-5., -5., 490., 280., 0x9fd6d2);
    let at = |x: f32, y: f32, z: f32| (240. + (x - y) * 21., 44. + (x + y) * 10.5 - z);
    let block = |p: &mut Pen, x: f32, y: f32, w: f32, d: f32, z: f32, h: f32, c: u32| {
        let (a, b, e, f) = (at(x, y, z + h), at(x + w, y, z + h), at(x + w, y + d, z + h), at(x, y + d, z + h));
        let low = |q: (f32, f32)| (q.0, q.1 + h);
        p.shape(&[f, e, low(e), low(f)], false, shade(c, -0.16)); p.shape(&[e, b, low(b), low(e)], false, shade(c, -0.36)); p.shape(&[a, b, e, f], false, shade(c, 0.12));
    };
    let roof = |p: &mut Pen, x: f32, y: f32, w: f32, d: f32, z: f32, h: f32, c: u32| {
        let o = 0.09;
        let (a, b, e, f) = (at(x - o, y - o, z), at(x + w + o, y - o, z), at(x + w + o, y + d + o, z), at(x - o, y + d + o, z));
        let (m, n) = (at(x - o, y + d / 2., z + h), at(x + w + o, y + d / 2., z + h));
        p.shape(&[a, b, n, m], false, shade(c, -0.1)); p.shape(&[m, n, e, f], false, shade(c, 0.1)); p.shape(&[b, e, n], false, shade(c, -0.4));
    };
    const MAP: [&str; 10] = ["ggtgggrtgg", "gTgAgGrgHg", "ggggggrggt", "rrrrrrrrrr", "gHgGgtrgwg", "gggggTrwww", "fffgHgrwww", "fffgggrgww", "fffgtgrggT", "gggTggrgtg"];
    for (y, row) in MAP.iter().enumerate() { for (x, c) in row.chars().enumerate() {
        let (a, b) = (x as f32, y as f32);
        let g = if (x + y) % 2 == 0 { 0x8fcf6a } else { 0x86c763 };
        match c {
            'w' => { block(&mut p, a, b, 1., 1., -9., 5., 0x4fb3d4); let q = at(a + 0.5, b + 0.5, -4.); if (x * 7 + y) % 3 == 0 { p.blob(q.0, q.1, 6., 1.2, 0xc4eef2); } }
            'r' => { block(&mut p, a, b, 1., 1., -9., 9., 0x8d93a8); let v = y != 3; let f = |s: f32, t: f32| if v { at(a + 0.5 + t, b + s, 0.) } else { at(a + s, b + 0.5 + t, 0.) }; if !(x == 6 && y == 3) { p.shape(&[f(0.3, -0.03), f(0.7, -0.03), f(0.7, 0.03), f(0.3, 0.03)], false, 0xf6efd8); } }
            'f' => { block(&mut p, a, b, 1., 1., -9., 9., 0xb07a4c); for k in 0..3 { let t = 0.2 + k as f32 * 0.3; for s in 0..4 { let q = at(a + 0.14 + s as f32 * 0.24, b + t, 0.); p.blob(q.0, q.1 - 3., 2.6, 3.4, if (x + y) % 2 == 0 { 0xf2c14e } else { 0x5da84f }); } } }
            _ => block(&mut p, a, b, 1., 1., -9., 9., g),
        }
    } }
    for (y, row) in MAP.iter().enumerate() { for (x, c) in row.chars().enumerate() {
        let (a, b) = (x as f32, y as f32);
        let win = |p: &mut Pen, x: f32, y: f32, z: f32, side: bool| { let f = |s: f32, h: f32| if side { at(x, y - s, z + h) } else { at(x + s, y, z + h) }; p.shape(&[f(0., 0.), f(0.17, 0.), f(0.17, 6.), f(0., 6.)], false, 0xffe08a); };
        match c {
            'T' | 't' => { let q = at(a + 0.5, b + 0.5, 0.); let k = if c == 'T' { 1.25 } else { 1. }; p.blob(q.0 + 4., q.1 + 1., 10. * k, 4., 0x6aab55); p.rect(q.0 - 1.6, q.1 - 7., 3.4, 7., 0x8d5f3c); for (i, w) in [9., 7.4, 5.2].into_iter().enumerate() { let y = q.1 - 5. - i as f32 * 6. * k; p.shape(&[(q.0 - w * k, y), (q.0, y - 11. * k), (q.0 + w * k, y), (q.0, y + 3.)], false, shade(0x3f9c62, i as f32 * 0.1)); p.shape(&[(q.0, y + 3.), (q.0, y - 11. * k), (q.0 + w * k, y)], false, shade(0x2f7d55, i as f32 * 0.06)); } }
            'H' | 'G' | 'A' => {
                let (wall, top, h) = match c { 'H' => (0xf6e4c3, 0xe2603f, 15.), 'G' => (0xe8eef2, 0x4f7fc2, 24.), _ => (0xf2c9a5, 0x7a5aa8, 33.) };
                block(&mut p, a + 0.1, b + 0.12, 0.8, 0.76, 0., h, wall);
                for k in 0..(h / 10.) as i32 { let z = 5. + k as f32 * 9.5; for s in [0.2, 0.55] { win(&mut p, a + s, b + 0.88, z, false); win(&mut p, a + 0.9, b + 0.98 - s, z, true); } }
                roof(&mut p, a + 0.1, b + 0.12, 0.8, 0.76, h, 10., top);
            }
            _ => {}
        }
        if (x, y) == (6, 7) { block(&mut p, a + 0.55, b + 0.1, 0.32, 0.62, 2., 5., 0xffc22e); block(&mut p, a + 0.58, b + 0.24, 0.26, 0.34, 7., 4., 0xe8f4f8); }
        if (x, y) == (2, 3) { block(&mut p, a + 0.1, b + 0.56, 0.66, 0.32, 2., 5., 0xe2502f); block(&mut p, a + 0.24, b + 0.59, 0.34, 0.26, 7., 4., 0xe8f4f8); }
    } }
    // the tile under the pointer, with the building about to be placed
    let q = [at(3., 7., 0.6), at(4., 7., 0.6), at(4., 8., 0.6), at(3., 8., 0.6)];
    for i in 0..4 { let (a, b) = (q[i], q[(i + 1) % 4]); p.limb(&[a, b], 2.4, 0xffffff); }
    for (i, c) in [0xe2603f, 0x4f7fc2, 0x3f9c62, 0x8d93a8, 0xf2c14e].into_iter().enumerate() {
        let x = 160. + i as f32 * 34.; p.shape(&[(x, 236.), (x + 28., 236.), (x + 28., 264.), (x, 264.)], false, if i == 1 { 0xffffff } else { 0x2f3f5c });
        p.shape(&[(x + 14., 241.), (x + 23., 245.5), (x + 14., 250.), (x + 5., 245.5)], false, shade(c, 0.2)); p.shape(&[(x + 5., 245.5), (x + 14., 250.), (x + 14., 260.), (x + 5., 255.5)], false, c); p.shape(&[(x + 23., 245.5), (x + 14., 250.), (x + 14., 260.), (x + 23., 255.5)], false, shade(c, -0.3));
    }
    for (i, (c, k)) in [(0xffc22e, 0.7), (0x6fd06a, 0.45), (0x5cc0ea, 0.85)].into_iter().enumerate() { let y = 12. + i as f32 * 15.; p.rect(24., y, 70., 9., 0x2f3f5c); p.rect(25.5, y + 1.5, 67. * k, 6., c); p.blob(17., y + 4.5, 6.4, 6.4, 0x2f3f5c); p.blob(17., y + 4.5, 4.6, 4.6, c); }
    p.pm
}

/// Four greens, a turn at a time.
fn handheld() -> Pixmap {
    const G: [u32; 4] = [0x1c3a2a, 0x47743c, 0x93b03c, 0xd3e07a];
    let mut p = Px::new(240, 135, G[3]);
    for y in 0..135 { for x in 0..240 { if y < 92 && bayer(x, y) < (y as f32 - 40.) / 260. { p.set(x, y, G[2]); } } }
    for (x, y, r) in [(182., 62., 42.), (56., 98., 48.)] { p.orb(x, y, r, 8., &[G[1]], 0., 0.); p.orb(x, y - 1., r - 2., 6.5, &[G[2]], 0., 0.); }
    // opponent: a round thing with leaf ears
    for (x, k) in [(164., -1.), (200., 1.)] { for i in 0..12 { let t = i as f32; p.orb(x + k * t * 0.7, 26. - t, 5.5 - (t - 5.).abs() * 0.7, 3., &[if i > 9 { G[0] } else { G[1] }], 0., 0.); } }
    p.orb(182., 42., 22., 20., &[G[0]], 0., 0.); p.orb(182., 42., 20.5, 18.5, &[G[1], G[2], G[2], G[3]], 0., 0.3);
    for x in [172, 188] { p.rect(x, 36, 5, 8, G[0]); p.rect(x + 1, 37, 2, 3, G[3]); } p.rect(178, 48, 9, 2, G[0]); p.rect(180, 50, 2, 3, G[3]);
    for x in [170., 194.] { p.orb(x, 60., 7., 4., &[G[0]], 0., 0.); p.orb(x, 59.5, 5.5, 3., &[G[2]], 0., 0.); }
    // yours, from behind and closer, so larger
    for i in 0..16 { let t = i as f32; p.orb(88. + t * 1.4, 84. - t * 2.4 - (t * 0.5).sin() * 3., 7. - t * 0.3, 6. - t * 0.25, &[G[0]], 0., 0.); p.orb(88. + t * 1.4, 84. - t * 2.4 - (t * 0.5).sin() * 3., 5.6 - t * 0.3, 4.6 - t * 0.25, &[G[1], G[2]], 0., 0.2); }
    p.orb(56., 84., 33., 30., &[G[0]], 0., 0.); p.orb(56., 84., 31., 28., &[G[1], G[1], G[2], G[3]], 0., 0.35);
    for i in 0..5 { let y = 62 + i * 7; let w = 7 - (i - 2i32).abs() * 2; p.rect(56 - w, y, w * 2, 3, G[0]); }
    for (x, k) in [(38., -1.), (74., 1.)] { for i in 0..14 { let t = i as f32; p.orb(x + k * t * 0.5, 60. - t, 6. - t * 0.4, 3., &[if i % 13 == 0 { G[0] } else { G[1] }], 0., 0.); } }
    let bar = |p: &mut Px, x: i32, y: i32, name: &str, lv: &str, hp: i32| { p.panel(x, y, 92, 24, G[3], G[0]); p.text(x + 6, y + 5, name, G[0]); p.text(x + 72, y + 5, lv, G[0]); p.text(x + 6, y + 14, "HP", G[1]); p.rect(x + 17, y + 14, 69, 5, G[0]); p.rect(x + 18, y + 15, hp, 3, G[2]); };
    bar(&mut p, 12, 12, "MOSSLUMP", "L 9", 26); bar(&mut p, 136, 74, "TIDEPUP", "L 11", 58);
    p.panel(2, 102, 236, 32, G[3], G[0]); p.panel(4, 104, 232, 28, G[3], G[1]);
    p.text(12, 111, "WHAT WILL", G[0]); p.text(12, 120, "TIDEPUP DO?", G[0]);
    p.panel(132, 102, 106, 32, G[3], G[0]);
    for (i, s) in ["STRIKE", "ITEM", "SWAP", "RUN"].iter().enumerate() { let (x, y) = (146 + (i as i32 % 2) * 48, 111 + (i as i32 / 2) * 10); p.text(x, y, s, G[0]); if i == 0 { for k in 0..3 { p.rect(x - 7 + k, y + k, 1, 5 - k * 2, G[0]); } } }
    p.big(4)
}

/// Ink line, one shadow, warm colours: the cosy life game.
fn cosy() -> Pixmap {
    let mut p = Pen::new("cosy", 480., 270., 2.);
    let v = View { w: 480., h: 270., cam: 60., t: 0.1, l: DAY };
    v.draw(&mut p, None, false);
    let y = 236.;
    ink(&mut p, 2.);
    for i in 0..5 { let x = 40. + i as f32 * 30.; p.blob(x, y + 4., 14., 5., 0x8d5f3c); for k in [-5., 0., 5.] { p.shape(&[(x + k - 3., y + 2.), (x + k * 1.5, y - 12. - (i as f32 * 2.)), (x + k + 3., y + 2.)], true, 0x5da84f); } if i > 1 { p.blob(x, y - 4. - i as f32 * 2., 4.4, 4.4, 0xe2502f); } }
    p.rect(388., y - 34., 46., 30., 0xb9824f); p.rect(384., y - 40., 54., 8., 0xd9a066);
    for i in 0..4 { p.blob(394. + i as f32 * 11., y - 44., 6., 6., [0xe2502f, 0xf2c14e, 0x7fb552, 0xe2502f][i]); }
    let mut other = LOOK; other.shirt = 0xf2c14e; other.scarf = 0x3fa39a; other.hair = 0x8a4a2c;
    rig::draw(&mut p, 226., y + 12., Act::Carry, 0.1, VIEWS[2].1, &LOOK);
    rig::draw(&mut p, 336., y + 8., Act::Sweep, 0.36, VIEWS[2].1, &other);
    ink(&mut p, 2.);
    p.shape(&[(12., 12.), (126., 12.), (126., 42.), (12., 42.)], false, 0xf6e4bf); p.blob(29., 27., 9., 9., 0xffc22e); p.rect(46., 22., 68., 10., 0xd9bd93); plain(&mut p); p.rect(47.5, 23.5, 44., 7., 0x7fb552);
    ink(&mut p, 2.);
    for i in 0..5 { let x = 300. + i as f32 * 34.; p.rect(x, 12., 29., 29., if i == 0 { 0xffe9b8 } else { 0xe3c795 }); match i { 0 => { p.limb(&[(x + 8., 34.), (x + 20., 20.)], 4., 0x9a6b45); p.blob(x + 20., 19., 5., 3.4, 0xc3cad6); } 1 => p.blob(x + 14.5, 27., 7., 7., 0xe2502f), 2 => p.shape(&[(x + 7., 34.), (x + 14., 16.), (x + 22., 34.)], true, 0x5da84f), 3 => p.blob(x + 14.5, 28., 8., 6., 0xb9824f), _ => {} } }
    p.pm
}

/// A board, clear shapes, bright glossy pieces.
fn puzzle() -> Pixmap {
    let mut p = Pen::new("puzzle", 480., 270., 2.);
    plain(&mut p);
    for i in 0..27 { p.rect(-5., i as f32 * 10., 490., 12., mix(0x5b3fa8, 0xe86fa4, i as f32 / 26.)); }
    for i in 0..14 { let (x, y, r) = (rnd(i, 0, 3) * 480., rnd(i, 1, 3) * 270., 12. + rnd(i, 2, 3) * 40.); p.glow(x, y, r, r, 0xffffff, 0.12); }
    let round = |p: &mut Pen, x: f32, y: f32, w: f32, h: f32, r: f32, c: u32| { p.rect(x + r, y, w - r * 2., h, c); p.rect(x, y + r, w, h - r * 2., c); for (a, b) in [(x + r, y + r), (x + w - r, y + r), (x + r, y + h - r), (x + w - r, y + h - r)] { p.blob(a, b, r * 0.985, r * 0.985, c); } };
    round(&mut p, 148., 11., 320., 250., 14., 0x33246b); round(&mut p, 152., 15., 312., 242., 11., 0x463287);
    let (n, m, s) = (9, 7, 34.);
    let gem = |p: &mut Pen, x: f32, y: f32, k: usize, r: f32| {
        let c = [0xff5a52, 0xffc22e, 0x3fc97a, 0x4aa8ff, 0xc86bff, 0xff8f3a][k];
        let poly = |n: usize, r: f32, o: f32, star: f32, dy: f32| -> Vec<(f32, f32)> { (0..n).map(|i| { let a = i as f32 * TAU / n as f32 + o; let q = if star > 0. && i % 2 == 1 { r * star } else { r }; (x + a.cos() * q, y + dy + a.sin() * q) }).collect() };
        let f = |r: f32, dy: f32| match k { 0 => poly(4, r * 1.1, -PI / 2., 0., dy), 1 => poly(10, r * 1.13, -PI / 2., 0.62, dy), 2 => poly(6, r, 0., 0., dy), 3 => poly(24, r * 0.95, 0., 0., dy), 4 => poly(3, r * 1.16, -PI / 2., 0., dy + r * 0.2), _ => poly(8, r, PI / 8., 0., dy) };
        p.shape(&f(r, 2.4), false, shade(c, -0.55)); p.shape(&f(r, 0.), false, c); p.shape(&f(r * 0.72, -0.6), false, shade(c, 0.28)); p.blob(x - r * 0.24, y - r * 0.34, r * 0.24, r * 0.15, 0xffffff);
    };
    for j in 0..m { for i in 0..n {
        let (x, y) = (155. + (i as f32 + 0.5) * s, 17. + (j as f32 + 0.5) * s);
        round(&mut p, x - 15.5, y - 15.5, 31., 31., 6., if (i + j) % 2 == 0 { 0x553d9c } else { 0x5f46ab });
        let won = j == 3 && (3..=6).contains(&i);
        if won { p.glow(x, y, 27., 27., 0xffffff, 0.75); }
        gem(&mut p, x, y, if won { 1 } else { ((rnd(i, j, 12) * 5.99) as usize + usize::from(j == 3)) % 6 }, if won { 14.5 } else { 11.8 });
    } }
    for i in 0..16 { let a = i as f32 * TAU / 16.; let (x, y) = (325. + a.cos() * 84., 136. + a.sin() * 34.); p.shape(&[(x, y - 5.), (x + 1.4, y - 1.4), (x + 5., y), (x + 1.4, y + 1.4), (x, y + 5.), (x - 1.4, y + 1.4), (x - 5., y), (x - 1.4, y - 1.4)], false, 0xfff3b0); }
    round(&mut p, 12., 12., 124., 154., 14., 0x33246b); round(&mut p, 16., 16., 116., 146., 11., 0xfff4e0);
    for (i, (k, q)) in [(1, 0.8), (0, 0.45), (3, 0.6)].into_iter().enumerate() { let y = 44. + i as f32 * 44.; gem(&mut p, 38., y, k, 13.); round(&mut p, 60., y - 6., 62., 12., 6., 0xd9c9b4); round(&mut p, 60., y - 6., 62. * q, 12., 6., 0x3fc97a); }
    round(&mut p, 12., 178., 124., 80., 14., 0x33246b);
    for i in 0..3 { let x = 38. + i as f32 * 36.; let r = if i == 1 { 17. } else { 14. }; let star: Vec<_> = (0..10).map(|k| { let a = k as f32 * TAU / 10. - PI / 2.; let q = if k % 2 == 1 { r * 0.5 } else { r }; (x + a.cos() * q, 218. + a.sin() * q) }).collect(); p.shape(&star, false, if i < 2 { 0xffc22e } else { 0x6a55a8 }); }
    p.pm
}

/// Black shapes in fog: only the outline tells you anything, so it must.
fn silhouette() -> Pixmap {
    let mut p = Pen::new("shadow", 480., 270., 2.);
    plain(&mut p);
    for i in 0..90 { p.rect(-5., i as f32 * 3., 490., 4., mix(0x4f6670, 0xd9dccb, (i as f32 / 70.).min(1.))); }
    p.glow(318., 120., 190., 150., 0xfff8dc, 0.75);
    for (n, (c, y)) in [(0xa3b0ab, 232.), (0x7c8d8c, 238.), (0x526468, 244.)].into_iter().enumerate() {
        for i in 0..11 {
            let r = |k: u32| rnd(i, n as i32, k);
            let (x, w) = (i as f32 * 50. + r(1) * 34. - 20., (4. + r(2) * 5.) * (1. + n as f32 * 0.5));
            let lean = (r(3) - 0.5) * 26.;
            p.shape(&[(x - w, y + 30.), (x - w * 0.55, y - 60.), (x + lean - w * 0.3, -9.), (x + lean + w * 0.4, -9.), (x + w * 0.5, y - 60.), (x + w * 1.3, y + 30.)], false, c);
            for k in 0..4 { let (h, s) = (y - 70. - k as f32 * 38. - r(4 + k) * 16., if k % 2 == 0 { 1. } else { -1. }); let l = 24. + r(9 + k) * 26.; p.limb(&[(x + lean * 0.4, h + 12.), (x + s * l * 0.5, h), (x + s * l, h - 12.)], 2. + n as f32, c); p.limb(&[(x + s * l * 0.5, h), (x + s * l * 0.8, h + 8.)], 1.6 + n as f32 * 0.5, c); }
        }
        p.glow(240., 236., 330., 46., 0xe6e8d8, 0.3);
    }
    let b = 0x0d1214;
    let ground: Vec<_> = (0..=48).map(|i| { let x = i as f32 * 10.; (x, 226. - 12. * (x / 70.).sin() + if x > 330. { (x - 330.) * -0.16 } else { 0. } + (rnd(i, 0, 5) - 0.5) * 3.) }).chain([(500., 280.), (-10., 280.)]).collect();
    p.shape(&ground, false, b);
    for i in 0..150 { let x = i as f32 * 3.3; let k = (x / 10.) as usize; let y = ground[k.min(48)].1 + 3.; let l = 4. + rnd(i, 1, 6) * 11.; p.shape(&[(x - 1.2, y), (x + (rnd(i, 2, 6) - 0.5) * 9., y - l), (x + 1.2, y)], false, b); }
    // a great wheel, chained, and the small one who has to pass it
    let (cx, cy) = (352., 150.);
    let wheel: Vec<_> = (0..56).map(|i| { let a = i as f32 * TAU / 56. + 0.06; let r = if i % 4 < 2 { 56. } else { 47. }; (cx + a.cos() * r, cy + a.sin() * r) }).collect();
    p.shape(&wheel, false, b); p.blob(cx, cy, 36., 36., 0xb9c0b3);
    for i in 0..5 { let a = i as f32 * TAU / 5. + 0.3; p.limb(&[(cx, cy), (cx + a.cos() * 42., cy + a.sin() * 42.)], 8., b); } p.blob(cx, cy, 11., 11., b);
    for i in 0..14 { p.blob(cx + 2., cy - 58. - i as f32 * 8., 2.2, 5.2, b); p.blob(cx + 2., cy - 58. - i as f32 * 8., 0.8, 3., 0x9aa7a4); }
    let dark = Look { skin: b, hair: b, shirt: b, legs: b, scarf: b, ..LOOK };
    let mut q = Pen::new("kid", 120., 120., 2.); (q.line, q.shadow, q.ink) = (0., false, b);
    rig::draw(&mut q, 50., 108., Act::Walk, 0.05, VIEWS[2].1, &dark);
    for i in q.pm.data_mut().chunks_exact_mut(4) { let a = i[3]; (i[0], i[1], i[2]) = ((13 * a as u32 / 255) as u8, (18 * a as u32 / 255) as u8, (20 * a as u32 / 255) as u8); }
    p.pm.draw_pixmap(0, 0, q.pm.as_ref(), &PixmapPaint::default(), Transform::from_row(0.62, 0., 0., 0.62, 262., 294.), None);
    p.glow(150., 190.5, 5., 5., 0xffffff, 0.9);
    for i in 0..60 { let (x, y) = (rnd(i, 0, 9) * 480., rnd(i, 1, 9) * 230.); p.glow(x, y, 1.6, 1.6, 0xfffbe6, 0.8); }
    p.glow(0., 135., 90., 230., 0x0d1214, 0.5); p.glow(480., 135., 70., 230., 0x0d1214, 0.5);
    p.pm
}

/// Light on black: every line adds up.
fn neon() -> Pixmap {
    let (w, h) = (960usize, 540usize);
    let mut buf = vec![[0.02f32, 0.015, 0.06]; w * h];
    let mut line = |a: (f32, f32), b: (f32, f32), c: u32, power: f32, wide: f32| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l = (dx * dx + dy * dy).max(1e-4);
        let r = wide * 9.;
        let col = [16, 8, 0].map(|s| (c >> s & 255) as f32 / 255.);
        for y in ((a.1.min(b.1) - r).max(0.) as usize)..((a.1.max(b.1) + r).clamp(0., h as f32) as usize) { for x in ((a.0.min(b.0) - r).max(0.) as usize)..((a.0.max(b.0) + r).clamp(0., w as f32) as usize) {
            let t = (((x as f32 - a.0) * dx + (y as f32 - a.1) * dy) / l).clamp(0., 1.);
            let d = ((x as f32 - a.0 - dx * t).powi(2) + (y as f32 - a.1 - dy * t).powi(2)).sqrt() / wide;
            let (g, core) = (((1. - d / 9.).max(0.)).powi(3) * 0.5 * power, (1.2 - d).clamp(0., 1.) * power);
            for k in 0..3 { buf[y * w + x][k] += col[k] * (g + core * 0.7) + core * 0.45; }
        } }
    };
    // the floor bends where something heavy or fast is
    let pull = |x: f32, y: f32| { let mut o = (x, y); for (cx, cy, s) in [(690., 190., -46.), (400., 330., 34.), (180., 130., -24.)] { let (dx, dy) = (x - cx, y - cy); let d = (dx * dx + dy * dy).sqrt().max(1.); let k = s * (-d / 90.).exp(); o.0 += dx / d * k; o.1 += dy / d * k; } o };
    for i in 0..25 { for k in 0..48 { let (a, x) = (i as f32 * 40., k as f32 * 20.); line(pull(x, a), pull(x + 20., a), 0x2c3fd0, 0.2, 1.); line(pull(a, x), pull(a, x + 20.), 0x2c3fd0, 0.2, 1.); } }
    let mut ring = |x: f32, y: f32, r: f32, n: usize, o: f32, c: u32, wide: f32| for i in 0..n { let f = |i: usize| { let a = i as f32 * TAU / n as f32 + o; (x + a.cos() * r, y + a.sin() * r) }; line(f(i), f(i + 1), c, 1., wide); };
    for (x, y, k) in [(690., 190., 0), (180., 130., 1), (806., 400., 2), (560., 90., 2), (120., 420., 0), (860., 110., 1), (620., 450., 1), (300., 80., 2)] {
        match k { 0 => { ring(x, y, 34., 4, 0.3, 0xff3f8f, 2.2); ring(x, y, 20., 4, 1.08, 0xff3f8f, 1.6); } 1 => { ring(x, y, 26., 3, 0.5, 0x3fffa0, 2.2); ring(x, y, 12., 3, 1.5, 0x3fffa0, 1.4); } _ => { ring(x, y, 22., 6, 0.2, 0xffb02e, 2.2); ring(x, y, 9., 6, 0.2, 0xffb02e, 1.4); } }
    }
    let (sx, sy, a) = (400f32, 330f32, -0.45f32);
    let f = |x: f32, y: f32| (sx + a.cos() * x - a.sin() * y, sy + a.sin() * x + a.cos() * y);
    for (p, q) in [((30., 0.), (-20., 20.)), ((-20., 20.), (-10., 0.)), ((-10., 0.), (-20., -20.)), ((-20., -20.), (30., 0.))] { line(f(p.0, p.1), f(q.0, q.1), 0x5fe8ff, 1.1, 2.6); }
    for i in 0..7 { for o in [-9., 9.] { let d = 56. + i as f32 * 36.; line(f(d, o), f(d + 15., o), 0xfff27a, 1., 2.); } }
    for i in 0..26 { let k = 26. + i as f32 * 5.; let o = (rnd(i, 0, 2) - 0.5) * k * 0.5; line(f(-k, o), f(-k - 6., o * 1.1), 0xff8a3a, 0.9 - i as f32 * 0.03, 1.5); }
    for i in 0..70 { let (t, r) = (rnd(i, 1, 4) * TAU, 26. + rnd(i, 2, 4) * 74.); let (x, y) = (560. + t.cos() * r, 260. + t.sin() * r); line((x, y), (x + t.cos() * 10., y + t.sin() * 10.), if i % 3 == 0 { 0xffffff } else { 0xff5a3a }, 0.9, 1.3); }
    for i in 0..3 { let x = 40. + i as f32 * 32.; line((x, 30.), (x + 9., 52.), 0x5fe8ff, 0.8, 1.6); line((x + 9., 52.), (x - 9., 52.), 0x5fe8ff, 0.8, 1.6); line((x - 9., 52.), (x, 30.), 0x5fe8ff, 0.8, 1.6); }
    line((720., 40.), (920., 40.), 0x4a2a6a, 0.6, 3.); line((720., 40.), (860., 40.), 0xff3f8f, 1., 3.);
    let mut o = Pixmap::new(w as u32, h as u32).unwrap();
    for (p, c) in o.data_mut().chunks_exact_mut(4).zip(&buf) { for k in 0..3 { p[k] = ((1. - (-c[k] * 1.5).exp()) * 255.) as u8; } p[3] = 255; }
    o
}

/// Two large figures, side on, and everything that says who is winning.
fn fighter() -> Pixmap {
    let mut p = Pen::new("fight", 480., 270., 2.);
    plain(&mut p);
    for i in 0..60 { p.rect(-5., i as f32 * 4., 490., 5., mix(0x3b2a63, 0xff9a5a, (i as f32 / 48.).min(1.))); }
    p.glow(240., 150., 150., 130., 0xffe9a8, 0.5); p.blob(240., 142., 52., 52., 0xfff0b8);
    for (x, w, h) in [(40., 170., 74.), (430., 190., 88.), (200., 160., 40.)] { p.shape(&[(x - w / 2., 206.), (x - w * 0.2, 206. - h * 0.8), (x, 206. - h), (x + w * 0.22, 206. - h * 0.62), (x + w / 2., 206.)], false, 0x7a4a7c); }
    for (x, s) in [(70., 1.), (410., 1.)] { let _ = s; p.rect(x - 34., 96., 7., 108., 0x4a2438); p.rect(x + 27., 96., 7., 108., 0x4a2438); p.shape(&[(x - 58., 100.), (x - 44., 84.), (x + 44., 84.), (x + 58., 100.), (x + 40., 95.), (x - 40., 95.)], false, 0x33182c); p.rect(x - 38., 112., 76., 5., 0x4a2438); for d in [-16., 16.] { p.glow(x + d, 130., 22., 22., 0xffb84a, 0.6); p.blob(x + d, 130., 7., 9., 0xff6a3a); p.blob(x + d, 130., 4., 6., 0xffd98a); } }
    p.rect(-5., 202., 490., 80., 0x8a4a3f); for i in 0..5 { p.rect(-5., 206. + i as f32 * i as f32 * 4., 490., 1.4, 0x6a3434); } for i in -9..10 { let x = i as f32; p.limb(&[(240. + x * 24., 203.), (240. + x * 62., 275.)], 1.6, 0x6a3434); }
    let mut fig = |act: Act, t: f32, x: f32, flip: bool, look: Look| {
        let mut q = Pen::new("fig", 150., 140., 3.4);
        rig::draw(&mut q, 75., 128., act, t, VIEWS[2].1, &look);
        p.glow(x, 242., 46., 8., 0x2b1530, 0.6);
        let k = 0.5 * 2.;
        p.pm.draw_pixmap(0, 0, q.pm.as_ref(), &PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() }, Transform::from_row(if flip { -k } else { k }, 0., 0., k, x * 2. + if flip { 255. * k } else { -255. * k }, 484. - 435. * k), None);
    };
    fig(Act::Hurt, 0.17, 306., true, Look { shirt: 0x6a4aa8, scarf: 0x3fd0c0, hair: 0xe8e0d0, legs: 0x2f2a4a, ..LOOK });
    fig(Act::Throw, 0.56, 186., false, Look { shirt: 0xf6efe0, scarf: 0xe2502f, legs: 0xf6efe0, ..LOOK });
    let (x, y) = (262., 166.);
    for (r, c) in [(40., 0xff7a2e), (30., 0xffd23f), (17., 0xffffff)] { let s: Vec<_> = (0..18).map(|i| { let a = i as f32 * TAU / 18. + 0.1; let q = if i % 2 == 0 { r * (0.8 + rnd(i, 0, 3) * 0.5) } else { r * 0.42 }; (x + a.cos() * q, y + a.sin() * q) }).collect(); p.shape(&s, false, c); }
    for i in 0..9 { let y = 60. + i as f32 * 21.; p.limb(&[(2. + rnd(i, 1, 4) * 30., y), (60. + rnd(i, 2, 4) * 60., y)], 1.6, 0xffe9c8); }
    // both bars empty toward the middle; the pale part is what was just lost
    for (s, hp, lost) in [(-1., 0.82, 0.9), (1., 0.38, 0.62)] { let f = |k: f32, y: f32| (240. + s * (26. + k * 178.) + s * (22. - y) * 0.3, y); let bar = |p: &mut Pen, a: f32, b: f32, y0: f32, y1: f32, c: u32| p.shape(&[f(a, y0), f(b, y0), f(b, y1), f(a, y1)], false, c); bar(&mut p, -0.02, 1.02, 13., 31., 0x1d1230); bar(&mut p, 0., 1., 16., 28., 0x5a2438); bar(&mut p, 0., lost, 16., 28., 0xfff0c8); bar(&mut p, 0., hp, 16., 28., if hp > 0.5 { 0xffc22e } else { 0xff5a3a }); for i in 0..2 { p.blob(240. + s * (36. + i as f32 * 13.), 40., 4.6, 4.6, 0x1d1230); if s < 0. && i == 0 { p.blob(240. + s * 36., 40., 3., 3., 0xffc22e); } } }
    p.blob(240., 23., 19., 19., 0x1d1230); digits(&mut p, 229., 15., "47", 3.2, 0xffffff);
    digits(&mut p, 24., 64., "3 HITS", 4.6, 0x1d1230); digits(&mut p, 22., 62., "3 HITS", 4.6, 0xffd23f);
    p.pm
}
fn digits(p: &mut Pen, x: f32, y: f32, s: &str, k: f32, c: u32) {
    let mut t = Px::new(s.len() as i32 * 4, 5, 0); t.text(0, 0, s, 1);
    for j in 0..5 { for i in 0..t.w { if t.get(i, j) == 1 { p.rect(x + i as f32 * k, y + j as f32 * k, k + 0.3, k + 0.3, c); } } }
}

/// Two colours and one accent. What you cannot see is as important as what you can.
fn roguelike() -> Pixmap {
    let (bg, fg, red) = (0x16141f, 0xe9e2cf, 0xe2502f);
    let mut p = Px::new(320, 180, bg);
    let rooms = [(1, 1, 8, 6), (12, 2, 9, 7), (2, 10, 7, 6), (13, 11, 8, 5)];
    let halls = [(8, 4, 5, 1), (5, 6, 1, 5), (16, 8, 1, 4), (8, 13, 6, 1)];
    let open = |x: i32, y: i32| rooms.iter().chain(&halls).any(|r| x >= r.0 && y >= r.1 && x < r.0 + r.2 && y < r.1 + r.3);
    let (hx, hy) = (15, 6);
    for y in 0..18 { for x in 0..23 {
        let near = (-1..=1).any(|b| (-1..=1).any(|a| open(x + a, y + b)));
        if !near { continue; }
        let d = (((x - hx) * (x - hx) + (y - hy) * (y - hy)) as f32).sqrt();
        let see = (1.25 - d / 6.5).clamp(0.12, 1.);
        for j in 0..10 { for i in 0..10 {
            let (a, b) = (x * 10 + i, y * 10 + j);
            let on = if open(x, y) { (i == 4 && j == 4) || (rnd(x, y, 3) > 0.86 && (i + j) % 5 == 0 && i < 6) } else { let r = j / 3; j % 3 != 2 && (i + r * 5) % 7 != 6 && j != 9 };
            if on && bayer(a, b) < see { p.set(a, b, fg); }
        } }
    } }
    let put = |p: &mut Px, x: i32, y: i32, s: &[&str], c: u32| { p.rect(x * 10, y * 10, 10, 10, bg); p.sprite(x * 10 + 1, y * 10, s, &[('#', c)], false); };
    let man = ["..###...", ".#####..", ".#.#.#..", "..###..#", ".#####.#", "#.###.##", "#.###..#", "..#.#...", ".##.##.."];
    let rat = ["........", "#.....#.", "##...##.", ".#####..", "##.#.##.", "#######.", ".#####.#", "..#.#..#", ".##.###."];
    let bone = ["..####..", ".######.", ".#.##.#.", ".######.", "..#..#..", "..####..", "#.####.#", ".#.##.#.", "..#..#.."];
    let chest = ["........", ".######.", "########", "#......#", "###..###", "#.#..#.#", "#..##..#", "########", "........"];
    let flask = ["...##...", "...##...", "..####..", "..#..#..", ".#....#.", ".######.", ".######.", "..####..", "........"];
    let stair = ["......##", "......##", "....####", "....####", "..######", "..######", "########", "########", "........"];
    let door = [".######.", "#......#", "#.####.#", "#.####.#", "#.####.#", "#.###..#", "#.####.#", "#.####.#", "#.####.#"];
    put(&mut p, hx, hy, &man, fg); put(&mut p, 18, 4, &bone, red); put(&mut p, 17, 7, &rat, red); put(&mut p, 13, 3, &chest, fg); put(&mut p, 19, 7, &flask, fg); put(&mut p, 11, 4, &door, fg); put(&mut p, 16, 9, &door, fg); put(&mut p, 19, 14, &stair, fg); put(&mut p, 3, 2, &flask, fg);
    for i in 0..5 { p.set(166 + i * 3, 63 - i * 3, fg); }
    p.rect(231, 0, 1, 180, fg);
    p.text(238, 8, "DEPTH 4", fg); p.text(238, 22, "HP", fg); p.panel(250, 21, 62, 7, bg, fg); p.rect(252, 23, 34, 3, red); p.text(238, 33, "XP", fg); p.panel(250, 32, 62, 7, bg, fg); p.rect(252, 34, 20, 3, fg);
    for (i, s) in ["SWORD +1", "ROPE", "FLASK X2", "OLD KEY"].iter().enumerate() { p.text(246, 52 + i as i32 * 9, s, fg); p.rect(239, 53 + i as i32 * 9, 3, 3, if i == 0 { red } else { fg }); }
    p.rect(238, 94, 75, 1, fg);
    for (i, s) in ["A DOOR OPENS.", "BONES RISE!", "THE RAT BITES", "YOU FOR 3.", "YOU HIT IT.", "", "YOUR TURN."].iter().enumerate() { p.text(238, 101 + i as i32 * 9, s, if i == 1 { red } else { fg }); }
    p.big(3)
}

/// A road made of rows: each row knows its distance, so it knows its width, its bend and its stripe.
fn racer() -> Pixmap {
    let mut p = Px::new(320, 180, 0);
    let hz = 84;
    p.sky(0, hz, &[0x2b1b5e, 0x5a2a86, 0xa83a90, 0xe85a80, 0xff9a62, 0xffd27a]);
    for i in 0..50 { let (x, y) = ((rnd(i, 0, 1) * 320.) as i32, (rnd(i, 1, 1) * 40.) as i32); p.set(x, y, 0xffe9f4); }
    for y in 28..hz { for x in 0..320 { let d = (((x - 186) * (x - 186) + (y - 64) * (y - 64)) as f32).sqrt(); if d < 34. && !(y > 56 && (y - 56) % 6 < (y - 52) / 9) { p.set(x, y, if y < 48 { 0xfff0a0 } else if y < 62 { 0xffc85a } else { 0xff8f5a }); } } }
    for x in 0..320 { let f = |k: f32, s: f32| ((x as f32 / k + s).sin() * 0.5 + 0.5) + ((x as f32 / k * 2.7 + s).sin() * 0.25 + 0.25); let a = (f(31., 1.) * 15.) as i32; p.rect(x, hz - a, 1, a, 0x6a2f86); let b = (f(19., 4.) * 7.) as i32; p.rect(x, hz - b, 1, b, 0x42206a); }
    let row = |y: i32| { let z = 90. / (y - hz) as f32; let bend = (180 - y) as f32; (z, 160. + bend * bend * 0.0125 - bend * 0.12, 190. / z / 1.02) };
    p.rect(0, hz, 320, 1, 0x2f8f7a);
    for y in hz + 1..180 {
        let (z, c, half) = row(y);
        let odd = ((z * 3.2 + 0.35) as i32) % 2 == 0;
        for x in 0..320 {
            let d = (x as f32 - c) / half;
            let col = if d.abs() < 0.9 { if d.abs() < 0.022 && odd || (d.abs() - 0.82).abs() < 0.014 { 0xf6efe0 } else if odd { 0x54506e } else { 0x4b4764 } } else if d.abs() < 1.03 { if odd { 0xe2502f } else { 0xf6efe0 } } else if odd { 0x2f8f7a } else { 0x27806f };
            p.set(x, y, col);
        }
    }
    let palm = |p: &mut Px, y: i32, side: f32| { let (_, c, half) = row(y); let x = c + side * half * 1.42; let h = half * 0.92; let n = h as i32;
        for i in 0..n { let t = i as f32 / h; p.rect((x + t * t * h * 0.16 * side - half * 0.02) as i32, y - i, (half * 0.05).max(1.) as i32, 1, if i % 4 < 2 { 0x3a1f3f } else { 0x52304a }); }
        let (tx, ty) = (x + h * 0.16 * side, y as f32 - h);
        for k in 0..9 { let a = k as f32 / 8. * PI; for i in 0..(h * 0.5) as i32 { let t = i as f32 / (h * 0.5); let (px, py) = (tx + a.cos() * t * h * 0.5, ty - a.sin() * t * h * 0.2 + t * t * h * 0.26); p.rect(px as i32, py as i32, 1 + (half * 0.012) as i32, 1 + ((1. - t) * half * 0.055) as i32, if k % 2 == 0 { 0x1f4a4a } else { 0x2f6b56 }); } } };
    for (y, s) in [(90, -1.), (92, 1.), (96, -1.), (102, 1.), (110, -1.), (126, 1.), (146, -1.)] { palm(&mut p, y, s); }
    let car = |p: &mut Px, x: i32, y: i32, k: f32, c: u32| {
        let mut r = |a: f32, b: f32, w: f32, h: f32, c: u32| p.rect(x + (a * k) as i32, y + (b * k) as i32, (w * k).ceil() as i32, (h * k).ceil() as i32, c);
        r(-32., -3., 64., 5., 0x1c1830); r(-29., -8., 12., 9., 0x15121f); r(17., -8., 12., 9., 0x15121f);
        r(-31., -18., 62., 12., shade(c, -0.25)); r(-31., -22., 62., 7., c); r(-29., -23., 58., 2., shade(c, 0.4));
        r(-21., -34., 42., 12., shade(c, -0.1)); r(-18., -32., 36., 9., 0x2b3f66); r(-18., -32., 36., 3., 0x7fb0e0); r(-22., -35., 44., 2., shade(c, 0.4));
        r(-29., -17., 15., 5., 0xffd23f); r(-29., -17., 9., 5., 0xff3a2e); r(14., -17., 15., 5., 0xffd23f); r(20., -17., 9., 5., 0xff3a2e); r(-7., -15., 14., 5., 0xf6efe0); r(-24., -4., 6., 2., 0x9a94b0); r(18., -4., 6., 2., 0x9a94b0);
    };
    let (_, c, h) = row(100); car(&mut p, (c - h * 0.4) as i32, 101, 0.24, 0x3fa9e0); let (_, c, h) = row(118); car(&mut p, (c + h * 0.42) as i32, 119, 0.5, 0xffc22e);
    car(&mut p, 152, 172, 1.15, 0xe2502f);
    p.text(9, 9, "LAP 2/3", 0x2b1b5e); p.text(8, 8, "LAP 2/3", 0xffffff); p.text(9, 18, "1:07.42", 0x2b1b5e); p.text(8, 17, "1:07.42", 0xffd23f); p.text(141, 9, "4TH OF 12", 0x2b1b5e); p.text(140, 8, "4TH OF 12", 0xffffff);
    for i in 0..18 { let c = if i < 13 { if i < 8 { 0x5fe0a0 } else { 0xffd23f } } else { 0x4b2a66 }; p.rect(256 + i * 3, 24 - i / 2, 2, 3 + i / 2, c); } p.text(268, 32, "214 KM/H", 0xffffff);
    p.big(3)
}

/// One ray for each column: how far is the wall, and which part of it was hit?
fn raycast() -> Pixmap {
    let mut p = Px::new(320, 180, 0);
    const MAP: [&str; 12] = ["111111111111", "1....2.....1", "1....2.....1", "1..........1", "1....2..1111", "122.22.....1", "1..........1", "1..3...3...1", "1..........1", "1..3...3...1", "1..........1", "111111111111"];
    let wall = |x: f32, y: f32| MAP[(y as usize).min(11)].as_bytes()[(x as usize).min(11)];
    let (px, py, dir, view) = (5.0f32, 10.2f32, -PI / 2. + 0.1, 150);
    let mut depth = vec![0f32; 320];
    let dim = |c: u32, d: f32, x: i32, y: i32| { let k = (1.12 - d / 8.5 + (bayer(x, y) - 0.5) * 0.14).clamp(0.1, 1.); let k = (k * 9.).round() / 9.; mix(0x0f0d1a, c, k) };
    for x in 0..320 {
        let cam = (x as f32 - 159.5) / 160.;
        let (dx, dy) = (dir.cos() - dir.sin() * cam * 0.72, dir.sin() + dir.cos() * cam * 0.72);
        let mut t = 0.; let (mut hx, mut hy);
        loop { t += 0.004; hx = px + dx * t; hy = py + dy * t; if wall(hx, hy) != b'.' || t > 14. { break; } }
        depth[x as usize] = t;
        let (fx, fy) = (hx.fract(), hy.fract());
        let side = fx.min(1. - fx) < fy.min(1. - fy);
        let u = ((if side { fy } else { fx }) * 32.) as i32;
        let kind = wall(hx, hy);
        let size = 112. / t;
        for y in 0..view {
            let v = (y as f32 - view as f32 / 2.) / size + 0.5;
            let c = if (0.0..1.).contains(&v) {
                let (a, b) = (u, (v * 32.) as i32);
                let base = match kind {
                    b'1' => { let r = b / 8; if b % 8 == 0 || (a + r % 2 * 8) % 16 == 0 { 0x3a3448 } else { shade(0x8a7f98, (rnd((a + r % 2 * 8) / 16, r, 2) - 0.5) * 0.4 + if b % 8 == 1 { 0.2 } else { 0. }) } }
                    b'2' => { if a % 8 == 0 { 0x3f2418 } else if b < 3 || b > 28 { 0x9a8f98 } else { shade(0xa9683c, (rnd(a, b / 9, 3) - 0.5) * 0.3) } }
                    _ => { if (b - 16).abs() < 9 && (a - 16).abs() < 7 { if (b - 16).abs() < 7 && (a - 16).abs() < 5 && (a + b) % 5 != 0 { 0x5fe0c0 } else { 0x2f5a5a } } else if b % 16 == 0 || a % 16 == 0 { 0x2c3f4a } else { 0x5a7f88 } }
                };
                dim(if side { shade(base, -0.28) } else { base }, t, x, y)
            } else {
                let d = 56. / (y as f32 - view as f32 / 2.).abs().max(1.);
                let (a, b) = (px + dx * d, py + dy * d);
                let e = ((a * 2.) as i32 + (b * 2.) as i32) % 2 == 0;
                dim(if v > 0.5 { if e { 0x6a5240 } else { 0x5a4434 } } else if e { 0x3a3650 } else { 0x343048 }, d, x, y)
            };
            p.set(x, y, c);
        }
    }
    // things in the room are flat pictures that always face you
    let mut things = [(4.7f32, 6.6f32, 0), (7.1, 5.2, 0), (4.1, 8.4, 1), (6.2, 7.6, 2), (2.6, 6.2, 1)];
    things.sort_by(|a, b| ((b.0 - px).powi(2) + (b.1 - py).powi(2)).total_cmp(&((a.0 - px).powi(2) + (a.1 - py).powi(2))));
    for (x, y, k) in things {
        let (rx, ry) = (x - px, y - py);
        let z = rx * dir.cos() + ry * dir.sin();
        if z < 0.3 { continue; }
        let sx = 160. + (-rx * dir.sin() + ry * dir.cos()) / z / 0.72 * 160.;
        let (s, foot) = (112. / z, 75. + 56. / z);
        let mut q = Px::new(48, 48, 1);
        match k {
            0 => { q.orb(24., 25., 15., 15., &[0x5a1f2c], 0., 0.); q.orb(24., 25., 14., 14., &[0x8f2f3c, 0xc9483f, 0xf08a5a], 0., 0.2); q.orb(24., 23., 7., 6.5, &[0xfff6d8], 0., 0.); q.orb(24., 24., 3.5, 4., &[0x2f7a5a], 0., 0.); q.rect(23, 22, 2, 4, 0x10141c); for i in 0..6 { q.rect(15 + i * 3, 33, 2, 3, 0xfff6d8); } for (a, b) in [(9, 11), (36, 11)] { for i in 0..7 { q.rect(a + i / 2, b + i - 5, 4 - i / 3, 2, 0xe9dfca); } } q.orb(24., 46., 11., 1.6, &[0x15121f], 0., 0.); }
            1 => { q.rect(12, 18, 24, 29, 0x33241f); for i in 0..22 { q.rect(13 + i, 19, 1, 27, shade(0x8a5a34, 0.25 - (i as f32 - 6.).abs() * 0.05)); } for y in [22, 40] { q.rect(12, y, 24, 3, 0x6f7688); q.rect(15, y, 5, 3, 0xb9c2d4); } q.orb(24., 19., 11.5, 3., &[0x5fe0a0], 0., 0.); }
            _ => { q.rect(14, 36, 20, 11, 0x1f4a3a); q.rect(15, 37, 18, 9, 0xf3f6fb); q.rect(22, 38, 4, 7, 0xe2502f); q.rect(20, 40, 8, 3, 0xe2502f); }
        }
        for j in 0..s as i32 { for i in 0..s as i32 {
            let (a, b) = ((sx - s / 2.) as i32 + i, (foot - s) as i32 + j);
            if !(0..320).contains(&a) || b >= view || depth[a as usize] < z { continue; }
            let c = q.get((i as f32 / s * 48.) as i32, (j as f32 / s * 48.) as i32);
            if c != 1 { p.set(a, b, dim(c, z * 0.7, a, b)); }
        } }
    }
    // what you hold, and its light
    for i in 0..26 { let w = 11 - i / 5; p.rect(205 - i / 3 - w, 149 - i, w * 2, 1, 0x1c1a28); for k in 0..w * 2 - 2 { p.set(206 - i / 3 - w + k, 149 - i, shade(0x6f7a94, 0.3 - (k as f32 - w as f32 * 0.6).abs() * 0.09)); } }
    p.rect(190, 134, 22, 3, 0xffc22e); p.orb(197., 124., 5., 4., &[0x1c1a28], 0., 0.); p.orb(197., 124., 3.6, 2.8, &[0x5fe8ff], 0., 0.);
    p.orb(212., 148., 15., 11., &[0x4a2430], 0., 0.); p.orb(212., 148., 13.5, 9.5, &[0xb9704a, 0xe8a478, 0xf6c79a], 0., 0.15); for i in 0..3 { p.rect(203 + i * 6, 141, 1, 6, 0x8f5238); }
    for d in [-4, 4] { p.rect(160 + d - 1, 75, 3, 1, 0xffffff); p.rect(160, 75 + d - 1, 1, 3, 0xffffff); }
    p.rect(0, 150, 320, 30, 0x2c2a3f); p.rect(0, 150, 320, 1, 0x8b86a8); for x in [70, 138, 182, 250] { p.rect(x, 151, 1, 29, 0x16141f); p.rect(x + 1, 151, 1, 29, 0x4f4b6b); }
    let mut big = |x: i32, s: &str, c: u32| { let mut t = Px::new(s.len() as i32 * 4, 5, 0); t.text(0, 0, s, 1); for j in 0..15 { for i in 0..t.w * 3 { if t.get(i / 3, j / 3) == 1 { p.set(x + i, 156 + j, c); } } } };
    big(18, "48", 0xffc22e); big(86, "87", 0xe2502f); big(200, "35", 0x5fe8ff);
    for (x, s) in [(21, "CELLS"), (90, "LIFE"), (202, "ARMOR"), (258, "KEYS")] { p.text(x, 173, s, 0xb9b4d0); }
    p.panel(145, 153, 31, 25, 0x4a4668, 0x16141f); p.orb(160., 167., 10., 10., &[0xc98f66, 0xf6c79a], 0., 0.); p.orb(160., 159., 11., 5., &[0x5a3320], 0., 0.); for x in [155, 162] { p.rect(x, 165, 4, 3, 0xffffff); p.rect(x + 2, 165, 2, 3, 0x2a1f3d); } p.rect(157, 172, 7, 1, 0x7a3a30);
    for (i, c) in [0xe2502f, 0x5fe8ff, 0x55506f].into_iter().enumerate() { p.rect(262 + i as i32 * 16, 158, 9, 6, c); p.rect(265 + i as i32 * 16, 164, 3, 6, c); }
    p.big(3)
}

type Game = (&'static str, fn() -> Pixmap);
fn main() {
    let dir = std::env::args().nth(1).expect("usage: game_looks <out dir>");
    std::fs::create_dir_all(&dir).unwrap();
    let all: [Game; 12] = [("platformer", platformer), ("rpg", rpg), ("isometric", isometric), ("handheld", handheld), ("cosy", cosy), ("puzzle", puzzle), ("silhouette", silhouette), ("neon", neon), ("fighter", fighter), ("roguelike", roguelike), ("racer", racer), ("raycast", raycast)];
    std::thread::scope(|s| for (name, f) in all { let dir = &dir; s.spawn(move || f().save_png(format!("{dir}/{name}.png")).unwrap()); });
}
