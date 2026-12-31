//! The pictures in the README: `cargo run --release --example readme_art -- ../docs <frames dir>`.
//! One scene, drawn at five stages of finish, and once as a loop.
use game_kit::pen::Pen;
use std::f32::consts::TAU;

const W: f32 = 960.;
const H: f32 = 400.;

/// What each stage adds: 1 values, 2 colour, 3 shadow side, 4 line and contact shadow, 5 light and air.
struct Scene { p: Pen, stage: u8, t: f32 }

impl Scene {
    /// `depth`: 0 near .. 3 far. Stage 1 keeps only that.
    fn c(&self, rgb: u32, depth: u8) -> u32 {
        if self.stage == 1 { [0x3a3a3a, 0x6e6e6e, 0x9a9a9a, 0xc4c4c4][depth as usize] } else { rgb }
    }
    /// Line and shading apply to near things only: far things stay simple.
    fn style(&mut self, near: bool, line: f32) {
        self.p.shadow = near && self.stage >= 3;
        self.p.line = if near && self.stage >= 4 { line } else { 0. };
    }
    fn sway(&self, phase: f32, by: f32) -> f32 { (self.t * TAU + phase).sin() * by }

    fn hills(&mut self, base: f32, tall: f32, step: f32, phase: f32, rgb: u32, depth: u8) {
        let mut pts = vec![(-40., H + 40.)];
        let mut x = -40.;
        while x <= W + 40. {
            pts.push((x, base - tall * (0.5 + 0.5 * (x / step + phase).sin() * (x / step * 0.43 + phase * 2.).cos())));
            x += 24.;
        }
        pts.push((W + 40., H + 40.));
        self.style(false, 0.);
        let c = self.c(rgb, depth);
        self.p.shape(&pts, false, c);
    }
    fn ground_shadow(&mut self, x: f32, y: f32, r: f32) {
        if self.stage >= 4 { self.p.glow(x + r * 0.35, y, r * 1.25, r * 0.3, 0x1d1838, 0.55); }
    }
    fn tree(&mut self, x: f32, y: f32, k: f32, leaf: u32) {
        self.ground_shadow(x, y, 34. * k);
        self.style(true, 2.4 * k.max(0.8));
        let s = self.sway(x, 2.2 * k);
        let (bark, leaf) = (self.c(0x7d4f3a, 0), self.c(leaf, 1));
        let at = |dx: f32, dy: f32| (x + dx * k, y - dy * k);
        self.p.shape(&[at(-6., 62.), at(6., 62.), at(10., 0.), at(-10., 0.)], false, bark);
        for (dx, dy, r, m) in [(-24., 74., 25., 0.6), (24., 76., 26., 0.7), (0., 102., 31., 1.)] { self.p.blob(x + dx * k + s * m, y - dy * k, r * k, r * 0.92 * k, leaf); }
    }
    fn rock(&mut self, x: f32, y: f32, k: f32) {
        self.ground_shadow(x, y, 26. * k);
        self.style(true, 2.2);
        let c = self.c(0x8f8aa3, 1);
        self.p.shape(&[(x - 26. * k, y), (x - 20. * k, y - 20. * k), (x - 2. * k, y - 31. * k), (x + 18. * k, y - 22. * k), (x + 25. * k, y)], false, c);
    }
    fn walker(&mut self, x: f32, y: f32, shirt: u32, hair: u32, face: f32, wave: bool) {
        self.ground_shadow(x, y, 20.);
        self.style(true, 2.3);
        let bob = self.sway(x, 1.);
        let y1 = y + bob;
        let (cloth, skin, hair, leg) = (self.c(shirt, 0), self.c(0xf2c79b, 0), self.c(hair, 0), self.c(0x3d4663, 0));
        self.p.rect(x - 9., y - 22., 7., 21., leg);
        self.p.rect(x + 2., y - 22., 7., 21., leg);
        let hand = if wave { (x + face * 24., y1 - 62. + self.sway(0., 5.)) } else { (x + face * 17., y1 - 24.) };
        self.p.shape(&[(x + face * 7., y1 - 46.), (hand.0 - face * 5., hand.1 - 2.), (hand.0, hand.1 - 6.), (hand.0 + face * 5., hand.1 + 2.), (x + face * 14., y1 - 30.)], false, cloth);
        self.p.blob(hand.0, hand.1 - 2., 4.5, 4.5, skin);
        self.p.shape(&[(x - 14., y1 - 47.), (x + 14., y1 - 47.), (x + 16., y1 - 17.), (x - 16., y1 - 17.)], true, cloth);
        self.p.blob(x, y1 - 61., 15., 15., skin);
        self.p.shape(&[(x - 17., y1 - 64.), (x - 13., y1 - 78.), (x + 12., y1 - 78.), (x + 17., y1 - 64.), (x, y1 - 71.)], true, hair);
        if self.stage >= 2 {
            self.style(false, 0.);
            for e in [2., 9.] { self.p.blob(x + face * e, y1 - 60., 1.7, 2.3, 0x2b2333); }
        }
    }
    fn fire(&mut self, x: f32, y: f32) {
        self.style(true, 2.);
        let wood = self.c(0x6b4231, 0);
        self.p.shape(&[(x - 24., y - 7.), (x + 22., y + 2.), (x + 22., y + 8.), (x - 24., y - 1.)], false, wood);
        self.p.shape(&[(x + 24., y - 7.), (x - 22., y + 2.), (x - 22., y + 8.), (x + 24., y - 1.)], false, wood);
        self.style(false, 0.);
        for (k, rgb) in [(1., 0xf0683a), (0.68, 0xffb347), (0.38, 0xfff0b0)] {
            let c = self.c(rgb, 3);
            let (a, b) = (self.sway(k * 3., 5.), (self.t * TAU * 2. + k * 5.).sin() * 5.);
            self.p.shape(&[(x - 15. * k, y - 3.), (x - 13. * k, y - 22. * k), (x - 2. * k + a * k, y - (50. + b) * k), (x + 11. * k, y - 25. * k), (x + 15. * k, y - 3.)], true, c);
        }
        if self.stage == 5 { for i in 0..6 {
            let up = (self.t + i as f32 / 6.).fract();
            self.p.glow(x + (i as f32 * 2.4).sin() * 22. + self.sway(i as f32, 5.), y - 40. - up * 90., 3., 3., 0xffd27a, 1. - up);
        } }
    }
}

fn scene(stage: u8, t: f32, scale: f32) -> Pen {
    let mut s = Scene { p: Pen::new("readme", W, H, scale), stage, t };
    s.style(false, 0.);
    // sky: flat until the last stage, which is where light belongs
    if stage < 5 { let c = s.c(0xf3c9a0, 3); let c = if stage == 1 { 0xdedede } else { c }; s.p.rect(-20., -20., W + 40., H + 40., c); }
    else { for i in 0..64 { let k = i as f32 / 63.; s.p.rough = 0.; s.p.rect(-20., k * 262. - 5., W + 40., H, mix(mix(0x5b5f9e, 0xf08a6c, (k * 1.5).min(1.)), 0xffe0a0, (k * 1.6 - 0.6).max(0.))); } s.p.rough = 0.7; }
    if stage == 5 { s.p.glow(690., 172., 210., 150., 0xffe9a8, 0.55); }
    let sun = if stage == 1 { 0xf4f4f4 } else { 0xfff3c4 };
    s.p.blob(690., 172., 38., 38., sun);
    for (i, (x, y, k)) in [(130., 62., 1.), (430., 40., 0.7), (850., 78., 0.85)].into_iter().enumerate() {
        let x = x + s.sway(i as f32 * 2., 5.);
        let c = if stage == 1 { 0xececec } else if stage == 5 { 0xf6b79a } else { 0xfbe5cf };
        for (dx, dy, r) in [(-34., 4., 17.), (0., -5., 25.), (34., 4., 18.)] { s.p.blob(x + dx * k, y + dy * k, r * 1.4 * k, r * 0.72 * k, c); }
    }
    let air = |rgb: u32, k: f32| if stage == 5 { mix(rgb, 0xf6a582, k) } else { rgb };
    s.hills(240., 96., 118., 0.6, air(0x8d8fc0, 0.42), 3);
    s.hills(268., 62., 92., 2.4, air(0x5f7fa0, 0.26), 2);
    s.hills(296., 34., 150., 4.2, air(0x5d9a78, 0.12), 2);
    s.hills(318., 18., 210., 1.1, 0x7fb069, 2);
    s.style(false, 0.);
    let path = if stage == 1 { 0xb4b4b4 } else { 0xe3c48d };
    s.p.shape(&[(560., 304.), (596., 304.), (560., 336.), (640., 372.), (700., 430.), (380., 430.), (450., 372.), (520., 336.)], true, path);
    if stage == 5 {
        // grass and firelight lie on the ground, so they come before anything that stands on it
        for i in 0..70 {
            let (x, y) = ((i as f32 * 137.5) % W, 332. + (i as f32 * 53.) % 66.);
            let l = s.sway(x, 1.5);
            s.p.shape(&[(x - 2., y), (x + l, y - 10.), (x + 2., y)], false, if i % 3 == 0 { 0xb9d977 } else { 0x5c9458 });
        }
        s.p.glow(478., 366., 200. + s.sway(0., 7.), 62. + s.sway(1., 3.), 0xffb65a, 0.5);
    }
    // back to front, by the feet
    for (x, y, k, leaf) in [(250., 312., 0.62, 0x5aa06a), (330., 318., 0.7, 0x6fb05c), (770., 314., 0.66, 0x5aa06a), (846., 322., 0.8, 0xd98e3f), (92., 338., 1.15, 0x4f9d69), (184., 350., 0.95, 0xe0a144), (916., 356., 1.2, 0x4f9d69)] { s.tree(x, y, k, leaf); }
    s.rock(700., 348., 0.9);
    s.rock(268., 366., 1.1);
    s.walker(400., 360., 0xe2574c, 0x4a2f2a, 1., false);
    s.fire(478., 368.);
    s.walker(566., 364., 0x3f7fb5, 0x2f2a3d, -1., true);
    s.walker(640., 384., 0xf0b541, 0x7a4a2c, -1., false);
    if stage == 5 {
        s.p.glow(0., H, 420., 90., 0x2a1f4a, 0.4);
        s.p.glow(W, H, 420., 90., 0x2a1f4a, 0.4);
    }
    s.p
}

fn mix(a: u32, b: u32, k: f32) -> u32 {
    (0..3).fold(0, |o, i| { let (x, y) = ((a >> (16 - 8 * i) & 255) as f32, (b >> (16 - 8 * i) & 255) as f32); o << 8 | (x + (y - x) * k.clamp(0., 1.)).round() as u32 })
}

fn main() {
    let mut args = std::env::args().skip(1);
    let docs = args.next().expect("docs folder");
    for i in 1..=5 { scene(i, 0.1, 0.75).pm.save_png(format!("{docs}/stage-{i}.png")).unwrap(); }
    if let Some(frames) = args.next() {
        std::fs::create_dir_all(&frames).unwrap();
        for i in 0..24 { scene(5, i as f32 / 24., 1.).pm.save_png(format!("{frames}/{i:02}.png")).unwrap(); }
    }
}
