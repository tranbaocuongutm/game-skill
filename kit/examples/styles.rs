//! One river, drawn flat once, in every look of `style.rs`: `cargo run --release --example styles -- <out dir> [scale] [look]`.
use game_kit::{pen::{shade, Pen}, rig::{self, Act, LOOK, VIEWS}, style};

/// 640 x 320 art units. Flat colours only: outline, texture and light belong to the look.
fn river(scale: f32) -> Pen {
    let mut p = Pen::new("river", 640., 320., scale);
    (p.rough, p.line, p.shadow) = (0., 0., false);
    let wave = |y: f32, a: f32, l: f32, o: f32| -> Vec<(f32, f32)> { (0..=33).map(|i| { let x = i as f32 * 20. - 10.; (x, y + a * ((x + o) / l).sin()) }).chain([(660., 340.), (-20., 340.)]).collect() };
    p.rect(-9., -9., 660., 340., 0x7cc6cf);
    p.shape(&wave(62., 7., 60., 0.), false, 0xb8dcc4);
    p.shape(&wave(112., 8., 75., 90.), false, 0xf9e2ac);
    p.blob(418., 104., 43., 43., 0xf0653f);
    for (x, y, k) in [(120., 46., 1.), (300., 30., 0.7), (560., 58., 0.9)] {
        let c: Vec<_> = [(-46., 6.), (-40., -5.), (-22., -7.), (-12., -19.), (8., -20.), (18., -9.), (36., -8.), (48., 4.), (30., 9.), (-30., 9.)].iter().map(|q: &(f32, f32)| (x + q.0 * k, y + q.1 * k)).collect();
        p.shape(&c, true, 0xfff6e2);
    }
    for i in 0..5 {
        let (x, y) = (236. + i as f32 * 22., 84. - (i % 3) as f32 * 11.);
        p.shape(&[(-11., -4.), (-5., -6.), (0., 0.), (5., -6.), (11., -4.), (5., -2.4), (0., 4.6), (-5., -2.4)].map(|q| (x + q.0, y + q.1)), false, 0x3a3550);
    }
    // limestone towers, far then near
    let tower = |p: &mut Pen, x: f32, w: f32, h: f32, base: f32, c: u32| {
        let f = |a: f32, b: f32| (x + a * w, base - b * h);
        p.shape(&[f(-0.56, -0.1), f(-0.5, 0.35), f(-0.38, 0.72), f(-0.2, 0.97), f(0.05, 1.04), f(0.25, 0.9), f(0.36, 0.62), f(0.5, 0.4), f(0.58, -0.1)], true, c);
        p.shape(&[f(0.08, -0.1), f(0.02, 0.4), f(0.12, 0.7), f(0.05, 0.96), f(0.24, 0.86), f(0.33, 0.6), f(0.46, 0.38), f(0.54, -0.1)], true, shade(c, -0.22));
    };
    for (x, w, h) in [(60., 96., 92.), (238., 84., 74.), (330., 70., 104.), (520., 110., 96.), (622., 90., 124.)] { tower(&mut p, x, w, h, 206., 0x86b9b4); }
    for (x, w, h) in [(-4., 110., 128.), (170., 76., 104.), (478., 70., 88.), (588., 104., 78.)] { tower(&mut p, x, w, h, 212., 0x4d8d8c); }
    p.shape(&wave(196., 5., 38., 20.), false, 0x6fae5e);
    p.shape(&wave(209., 2., 50., 0.), false, 0x3b8ea5);
    // the river: bands, and the sun broken into strips
    for (i, y) in [222., 240., 262., 288.].into_iter().enumerate() {
        for k in 0..5 { let x = (k * 151 + i * 67) as f32 % 690. - 30.; p.blob(x, y, 44. - i as f32 * 3., 2.6 + i as f32 * 0.4, 0x6db9c1); }
        p.blob(418. + [0., 9., -8., 5.][i], y - 4., 40. - i as f32 * 7., 3.2, 0xffb27a);
    }
    // left bank with a house on posts
    p.shape(&[(-20., 206.), (70., 203.), (150., 212.), (196., 226.), (176., 238.), (90., 250.), (-20., 256.)], true, 0x86bf5a);
    p.shape(&[(-20., 240.), (70., 243.), (150., 234.), (194., 227.), (176., 241.), (90., 258.), (-20., 266.)], true, 0xb88a52);
    for x in [62., 92., 122., 150.] { p.rect(x, 208., 5., 24., 0x6d4433); }
    p.rect(54., 204., 108., 6., 0x8f5c3f);
    p.rect(62., 164., 92., 41., 0xf6e4bf);
    p.rect(124., 164., 30., 41., 0xd9bd93);
    p.rect(98., 174., 18., 31., 0x7a4634);
    for x in [72., 130.] { p.rect(x, 175., 15., 15., 0xffcf5a); p.rect(x + 6.5, 175., 2., 15., 0x7a4634); }
    p.shape(&[(44., 168.), (66., 128.), (150., 128.), (172., 168.)], false, 0xd9502f);
    p.shape(&[(120., 168.), (126., 128.), (150., 128.), (172., 168.)], false, 0xa93a2c);
    for y in [138., 148., 158.] { let k = (y - 128.) / 40.; p.rect(66. - 22. * k, y, 84. + 44. * k, 1.8, 0x8c2f27); }
    // palm
    let leaf = |p: &mut Pen, x: f32, y: f32, a: f32, l: f32, c: u32| {
        let f = |k: f32, o: f32| (x + a.cos() * l * k - o * a.sin() * a.cos().signum(), y + a.sin() * l * k + k * k * l * 0.55 + o * a.cos().abs());
        p.shape(&[f(0., -1.), f(0.35, -6.), f(0.7, -5.), f(1., 2.), f(0.66, 4.), f(0.3, 3.)], true, c);
    };
    p.limb(&[(28., 236.), (24., 190.), (36., 128.)], 8., 0x9a6b45);
    for i in 0..8 { let a = -2.9 + i as f32 * 0.37; leaf(&mut p, 36., 127., a, 46., if i % 2 == 0 { 0x3f8f55 } else { 0x2d6f4d }); }
    for x in [31., 40.] { p.blob(x, 132., 4.4, 5., 0xb0642f); }
    // boat, and someone standing in it with a pole
    let (x, y) = (318., 246.);
    p.blob(x + 4., y + 15., 84., 5., 0x2a6b85);
    p.limb(&[(x + 88., y - 82.), (x + 34., y + 34.)], 3.4, 0xc99a4d);
    p.shape(&[(x - 88., y - 10.), (x - 60., y + 1.), (x + 54., y + 1.), (x + 84., y - 13.), (x + 60., y + 15.), (x - 56., y + 15.)], false, 0x8d5233);
    p.shape(&[(x - 80., y - 3.), (x - 60., y + 1.), (x + 54., y + 1.), (x + 76., y - 6.), (x + 71., y + 1.), (x + 56., y + 6.), (x - 60., y + 6.)], false, 0xc07b45);
    p.shape(&[(x - 48., y + 1.), (x - 44., y - 22.), (x - 26., y - 32.), (x - 6., y - 24.), (x - 2., y + 1.)], true, 0xe3b866);
    p.shape(&[(x - 24., y + 1.), (x - 18., y - 29.), (x - 6., y - 24.), (x - 2., y + 1.)], true, 0xb98a45);
    for d in [-6., 6.] { p.limb(&[(x + 34. + d * 0.5, y - 26.), (x + 34. + d * 1.3, y + 1.)], 8., 0x33405f); }
    p.shape(&[(x + 24., y - 24.), (x + 25., y - 52.), (x + 34., y - 58.), (x + 45., y - 52.), (x + 46., y - 24.)], true, 0xe2502f);
    p.limb(&[(x + 42., y - 50.), (x + 58., y - 46.), (x + 68., y - 40.)], 6.5, 0xb93c26);
    p.limb(&[(x + 29., y - 49.), (x + 42., y - 36.), (x + 60., y - 24.)], 6.5, 0xb93c26);
    for (a, b) in [(68., -40.), (60., -23.)] { p.blob(x + a, y + b, 4., 4., 0xf0bd90); }
    p.blob(x + 36., y - 64., 9.5, 9.5, 0xf0bd90);
    p.shape(&[(x + 14., y - 65.), (x + 37., y - 87.), (x + 60., y - 65.), (x + 37., y - 61.)], false, 0xf7d98b);
    p.shape(&[(x + 38., y - 62.), (x + 37., y - 87.), (x + 60., y - 65.)], false, 0xd3a556);
    // lotus in front
    for (x, y, k) in [(446., 292., 1.), (508., 304., 1.2), (566., 284., 0.9), (612., 302., 1.25), (228., 306., 1.), (166., 296., 0.8), (100., 306., 1.15), (36., 296., 0.95)] {
        p.blob(x, y, 32. * k, 9. * k, 0x2f7d5b);
        p.blob(x - 4. * k, y - 2. * k, 25. * k, 6. * k, 0x57a869);
    }
    for (x, y, k) in [(478., 272., 1.), (588., 264., 1.15), (132., 276., 0.95), (62., 286., 0.7)] {
        p.limb(&[(x, y + 26. * k), (x + 1., y + 4.)], 3., 0x2f7d5b);
        for (i, a) in [-1.05f32, 1.05, -0.55, 0.55, 0.].into_iter().enumerate() {
            let f = |l: f32, o: f32| (x + (a.sin() * l + a.cos() * o) * k, y + (6. - a.cos() * l + a.sin() * o) * k);
            p.shape(&[f(0., -2.), f(9., -6.), f(23., 0.), f(9., 6.), f(0., 2.)], true, if i < 2 { 0xe0709a } else if i < 4 { 0xf394b4 } else { 0xffc4d3 });
        }
        p.blob(x, y + 6. * k, 5. * k, 3. * k, 0xffd257);
    }
    p
}

/// Six telling poses on a clear ground, for the cover about motion.
fn poses(scale: f32) -> Pen {
    let mut p = Pen::new("poses", 640., 170., scale);
    for (i, (act, t)) in [(Act::Walk, 0.02), (Act::Run, 0.2), (Act::Jump, 0.45), (Act::Chop, 0.44), (Act::Throw, 0.5), (Act::Sweep, 0.3)].into_iter().enumerate() {
        rig::draw(&mut p, 58. + i as f32 * 104., 152., act, t, VIEWS[2].1, &LOOK);
    }
    p
}

fn main() {
    let arg: Vec<String> = std::env::args().skip(1).collect();
    let dir = arg.first().expect("usage: styles <out dir> [scale] [look]");
    let k: f32 = arg.get(1).map_or(1., |v| v.parse().expect("scale is a number"));
    std::fs::create_dir_all(dir).unwrap();
    let flat = river(k).pm;
    flat.save_png(format!("{dir}/flat.png")).unwrap();
    poses(k).pm.save_png(format!("{dir}/poses.png")).unwrap();
    std::thread::scope(|s| for look in style::ALL.into_iter().filter(|l| arg.get(2).is_none_or(|w| w == l)) {
        let flat = &flat;
        s.spawn(move || style::apply(look, flat, k).unwrap().save_png(format!("{dir}/{look}.png")).unwrap());
    });
}
