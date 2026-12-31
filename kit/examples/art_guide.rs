//! The pictures that go with the art pages: `cargo run --release --example art_guide -- ../docs <frames dir>`.
use game_kit::{pen::{shade, Pen}, rig::{self, Act, LOOK, VIEWS}, scene::{ink, mix, plain, View, DARK, DAY, DUSK, NIGHT}};
use std::f32::consts::{PI, TAU};
use tiny_skia::Pixmap;

const PAPER: u32 = 0xf4efe4;

fn page(w: f32, h: f32, rgb: u32) -> Pen {
    let mut p = Pen::new("guide", w, h, 1.);
    (p.rough, p.line, p.shadow) = (0., 0., false);
    p.rect(-9., -9., w + 18., h + 18., rgb);
    p
}
/// Blend one pixel. `a` is 0..1.
fn dot(pm: &mut Pixmap, x: i32, y: i32, rgb: u32, a: f32) {
    if x < 0 || y < 0 || x >= pm.width() as i32 || y >= pm.height() as i32 || a <= 0. { return; }
    let i = (y as usize * pm.width() as usize + x as usize) * 4;
    for (k, s) in [16, 8, 0].into_iter().enumerate() {
        let d = pm.data()[i + k] as f32;
        pm.data_mut()[i + k] = (d + ((rgb >> s & 255) as f32 - d) * a.min(1.)).round() as u8;
    }
}

// ---------------------------------------------------------------- draw2d: light on a form

#[derive(Clone, Copy, PartialEq)]
enum Skin { Clay, Metal, Glass, Wood, Moss, Water }

/// Painted from the surface normal, in steps: 1 flat, 2 two tones, 3 soft turn, 4 bounced light, 5 highlight and rim.
fn ball(p: &mut Pen, cx: f32, cy: f32, r: f32, base: u32, skin: Skin, step: u8) {
    let l = { let v = [-0.52f32, -0.62, 0.59]; let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt(); v.map(|c| c / n) };
    let soft = |e: f32, v: f32, w: f32| ((v - e) / w + 0.5).clamp(0., 1.);
    for y in (cy - r - 5.) as i32..=(cy + r + 5.) as i32 {
        for x in (cx - r - 5.) as i32..=(cx + r + 5.) as i32 {
            let (dx, dy) = ((x as f32 + 0.5 - cx) / r, (y as f32 + 0.5 - cy) / r);
            let ang = dy.atan2(dx);
            let fuzz = if skin == Skin::Moss && step > 1 { 1. + 0.035 * (ang * 23.).sin() + 0.025 * (ang * 41. + 1.).sin() } else { 1. };
            let d = (dx * dx + dy * dy).sqrt() / fuzz;
            let cover = ((1. - d) * r + 0.5).clamp(0., 1.);
            if cover <= 0. { continue; }
            let nz = (1. - d.min(1.).powi(2)).sqrt();
            let n = [dx, dy, nz];
            let lit = n[0] * l[0] + n[1] * l[1] + n[2] * l[2];
            let mut c = base;
            if step == 2 { c = mix(shade(base, -0.38), base, soft(0.12, lit, 0.03)); }
            if step >= 3 {
                // light, turn, shadow: the shadow is darkest just past the turn
                c = mix(shade(base, -0.42), base, soft(0.12, lit, 0.3));
                c = mix(c, shade(base, 0.28), soft(0.72, lit, 0.4));
            }
            if step >= 4 { c = mix(c, 0x8fa5e8, soft(0.5, n[1], 0.7) * soft(-0.15, -lit, 0.5) * soft(0.45, d, 0.7) * 0.42); }
            if step >= 5 {
                let up = 2. * lit * n[2] - l[2]; // reflection of the light toward the eye
                let (mut spark, mut tight) = (0.55, 0.93);
                match skin {
                    Skin::Clay => {}
                    Skin::Metal => {
                        // metal has no colour of its own to speak of: it shows sky above, ground below, a hard line between
                        let h = n[1] + 0.12 * (n[0] * 3.).sin();
                        c = if h < 0. { mix(0xf3f6fb, 0x7f8ba3, soft(-0.42, h, 0.7)) } else { mix(0x3a3f55, 0xb9a58c, soft(0.45, h, 0.6)) };
                        c = mix(c, base, 0.22);
                        (spark, tight) = (1., 0.95);
                    }
                    Skin::Glass => {
                        // see through: light gathers on the far side, the edge is darkest
                        c = mix(mix(PAPER, base, 0.3), shade(base, -0.35), soft(0.9, d, 0.25));
                        c = mix(c, 0xffffff, soft(0.35, n[0] * 0.55 + n[1] * 0.75, 0.5) * soft(-0.86, -d, 0.12) * 0.75);
                        (spark, tight) = (1., 0.95);
                    }
                    Skin::Wood => {
                        let g = ((n[1] * 9. + (n[0] * 2.2).sin() * 1.6 + n[2] * 3.).sin() * 0.5 + 0.5).powi(3);
                        c = mix(c, shade(base, -0.45), g * 0.55);
                        (spark, tight) = (0.18, 0.8);
                    }
                    Skin::Moss => {
                        let s = ((x * 7 + y * 13) as f32 * 0.7).sin() * ((x * 3 - y * 5) as f32 * 0.9).sin();
                        c = mix(c, if s > 0. { shade(c, 0.22) } else { shade(c, -0.22) }, s.abs() * 0.8);
                        c = mix(c, shade(base, 0.6), soft(0.86, d, 0.25) * soft(0., -n[1], 0.8) * 0.8);
                        spark = 0.;
                    }
                    Skin::Water => {
                        let w = (n[1] * 11. + (n[0] * 5.).sin() * 1.4).sin();
                        c = mix(mix(0x9fe3e6, base, soft(-0.1, n[1], 1.2)), 0xffffff, soft(0.86, w, 0.1) * 0.65 * nz);
                        (spark, tight) = (1., 0.95);
                    }
                }
                c = mix(c, 0xffffff, soft(tight, up, 0.05) * spark);
                if skin == Skin::Clay { c = mix(c, 0xffe2b0, soft(0.93, d, 0.12) * soft(0.1, lit, 0.4) * 0.5); }
            }
            dot(&mut p.pm, x, y, c, cover);
        }
    }
}

fn draw2d() -> Pen {
    let mut p = page(960., 380., PAPER);
    let red = 0xd9604c;
    for i in 0..6u8 {
        let (x, y) = (85. + i as f32 * 158., 100.);
        if i == 5 { p.glow(x + 22., y + 62., 74., 15., 0x2a2048, 0.6); p.glow(x + 8., y + 61., 34., 6., 0x2a2048, 0.7); }
        ball(&mut p, x, y, 60., if i == 0 { NIGHT } else { red }, Skin::Clay, i.max(1));
    }
    for (i, (s, c)) in [(Skin::Clay, 0xd9885c), (Skin::Metal, 0x9fb0c8), (Skin::Glass, 0x5bb0a8), (Skin::Wood, 0xb77b48), (Skin::Moss, 0x6fa04c), (Skin::Water, 0x2f7fb8)].into_iter().enumerate() {
        let (x, y) = (85. + i as f32 * 158., 275.);
        p.glow(x + 22., y + 62., 74., 15., 0x2a2048, if s == Skin::Glass { 0.3 } else { 0.6 });
        ball(&mut p, x, y, 60., c, s, 5);
    }
    p
}

// ---------------------------------------------------------------- sprites: build, turn, states

fn plant(p: &mut Pen, x: f32, y: f32, stage: usize, sway: f32) {
    ink(p, 2.);
    p.shape(&[(x - 24., y), (x - 17., y - 9.), (x, y - 12.), (x + 17., y - 9.), (x + 24., y), (x, y + 5.)], true, 0x7a5240);
    if stage == 0 { p.blob(x, y - 11., 5., 4., 0xe9cf9a); return; }
    let h = [0., 16., 40., 58., 58., 40.][stage];
    let (stem, leaf) = if stage == 5 { (0x9c8550, 0xb79a5a) } else { (0x5c9458, 0x7fb552) };
    let bow = if stage == 5 { 15. } else { sway };
    let top = (x + bow, y - 8. - h);
    p.limb(&[(x, y - 8.), (x, y - 8. - h * 0.6), top], 4.5, stem);
    for i in 0..stage.min(3) {
        let (ly, s, l) = (y - 13. - h * 0.27 * i as f32, if i % 2 == 0 { 1. } else { -1. }, 13. + stage.min(3) as f32 * 3.);
        let drop = if stage == 5 { 13. } else { -9. };
        p.shape(&[(x, ly), (x + s * l * 0.5, ly + drop - 5.), (x + s * l, ly + drop), (x + s * l * 0.6, ly + drop * 0.3 + 5.)], true, leaf);
    }
    if stage == 3 { p.blob(top.0, top.1, 7., 8., 0x9cc65a); }
    if stage == 4 { for a in 0..6 { let a = a as f32 * TAU / 6.; p.blob(top.0 + a.cos() * 11., top.1 + a.sin() * 10., 8., 7., 0xf0b541); } p.blob(top.0, top.1, 7.5, 7., 0x8a5a3c); }
    if stage == 5 { p.blob(top.0 + 4., top.1 + 4., 7., 8., 0x8a6a4a); }
}

fn sprites() -> Pen {
    let mut p = page(960., 400., PAPER);
    p.rect(-9., 210., 990., 200., 0xe7dfce);
    // from a sentence of shapes to a character: circle, bean, sticks, then the finish
    let base = 178.;
    let blue = 0x9db7d6;
    for step in 0..3 {
        let x = 70. + step as f32 * 105.;
        let j = rig::solve(&Act::Walk.pose(0.02));
        let at = |v: [f32; 3]| (x + v[0], base - v[1] - 0.);
        plain(&mut p);
        if step == 0 {
            for l in j.legs.iter().chain(j.arms.iter()) { p.limb(&l.map(at), 3., NIGHT); }
            p.limb(&[at(j.hip), at(j.chest), at(j.neck)], 3., NIGHT);
            for v in j.legs.iter().chain(j.arms.iter()).flatten() { let q = at(*v); p.blob(q.0, q.1, 3.4, 3.4, 0xe2574c); }
            let h = at(j.head); p.blob(h.0, h.1, 15., 15., NIGHT); p.blob(h.0, h.1, 12., 12., PAPER);
        } else if step == 1 {
            for l in j.legs.iter() { p.limb(&l.map(at), 10., shade(blue, -0.25)); }
            let (h, c, a) = (at(j.hip), at(j.chest), at(j.head));
            p.limb(&[h, c], 23., blue);
            for l in j.arms.iter() { p.limb(&l.map(at), 8., shade(blue, -0.12)); }
            p.blob(a.0, a.1, 16., 16., blue);
        } else { ink(&mut p, 2.2); rig::draw(&mut p, x, base, Act::Walk, 0.02, 0., &LOOK); }
    }
    ink(&mut p, 2.2);
    for (i, (_, yaw)) in VIEWS.iter().rev().enumerate() {
        let x = 420. + i as f32 * 112.;
        p.glow(x + 5., base + 1., 26., 7., 0x2a2048, 0.5);
        rig::draw(&mut p, x, base, Act::Idle, 0.2, *yaw, &LOOK);
    }
    for s in 0..6 { p.glow(70. + s as f32 * 82., 366., 32., 6., 0x2a2048, 0.4); plant(&mut p, 70. + s as f32 * 82., 362., s, 1.5); }
    // the same drawing code, other colours
    let looks = [(0xe2574c, 0x3d4663, 0xf2c79b, 0x2f2a3d, 0xf0b541), (0x4f9d69, 0x6b4a3a, 0xc98d62, 0x2b1d1d, 0xf4efe4), (0xf0b541, 0x46506e, 0x8a5a3c, 0x1f1a24, 0x3f7fb5), (0x8e6bb0, 0x3a3350, 0xffdcc0, 0xc98a3c, 0x5bb0a8)];
    for (i, (shirt, legs, skin, hair, scarf)) in looks.into_iter().enumerate() {
        let x = 600. + i as f32 * 98.;
        ink(&mut p, 2.2);
        p.glow(x + 5., 367., 26., 7., 0x2a2048, 0.5);
        rig::draw(&mut p, x, 366., [Act::Walk, Act::Carry, Act::Idle, Act::Run][i], 0.1, [0.5, 0.6, 1.2, 0.][i], &rig::Look { shirt, legs, skin, hair, scarf });
    }
    p
}

// ---------------------------------------------------------------- scenes: layers, light, parallax

fn scenes() -> Pen {
    let mut p = page(960., 520., NIGHT);
    let put = |p: &mut Pen, q: &Pen, x: i32, y: i32| p.pm.draw_pixmap(x, y, q.pm.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
    let new = |w: f32, h: f32, bg: u32| page(w, h, bg);
    for i in 0..6 {
        // drawn large, shown small: the thumbnail keeps the true proportions
        let mut q = new(400., 270., [0xffffff, 0x3c3548][(i > 0) as usize]);
        View { w: 400., h: 270., cam: 160., t: 0.1, l: DAY }.draw(&mut q, Some(i), false);
        let t = tiny_skia::Transform::from_row(0.37, 0., 0., 0.37, 12. + i as f32 * 157.4, 12.);
        p.pm.draw_pixmap(0, 0, q.pm.as_ref(), &tiny_skia::PixmapPaint { quality: tiny_skia::FilterQuality::Bicubic, ..Default::default() }, t, None);
    }
    for (i, l) in [DAY, DUSK, DARK].into_iter().enumerate() {
        let mut q = new(304., 382., 0);
        View { w: 304., h: 382., cam: 175., t: 0.1, l }.draw(&mut q, None, true);
        put(&mut p, &q, 12 + i as i32 * 316, 126);
    }
    p
}

// ---------------------------------------------------------------- actions: key poses, and the loop

fn actions() -> Pen {
    let mut p = page(960., 640., PAPER);
    let rows: [(Act, [f32; 6]); 4] = [(Act::Run, [0., 0.13, 0.27, 0.5, 0.63, 0.77]), (Act::Jump, [0., 0.2, 0.32, 0.52, 0.76, 1.]), (Act::Chop, [0., 0.2, 0.46, 0.53, 0.6, 0.85]), (Act::Throw, [0., 0.2, 0.44, 0.545, 0.7, 1.])];
    for (r, (act, ts)) in rows.into_iter().enumerate() {
        let y = 146. + r as f32 * 158.;
        plain(&mut p);
        p.rect(20., y + 1., 920., 3., 0xd8cdb8);
        // the pose that must be readable alone gets a light behind it
        let hot = [0usize, 3, 4, 3][r];
        p.glow(95. + hot as f32 * 154., y - 48., 76., 72., 0xffd06a, 0.6);
        for (i, t) in ts.into_iter().enumerate() {
            let x = 95. + i as f32 * 154.;
            plain(&mut p);
            let hop = (act.pose(t).hip[1] - 40.).max(0.);
            p.glow(x + 4., y + 2., 28. - hop * 0.3, 6., 0x2a2048, 0.5 - hop * 0.008);
            // line of action: one curve from the back foot through the body to the head
            let j = rig::solve(&act.pose(t));
            let foot = if j.legs[0][2][0] < j.legs[1][2][0] { j.legs[0][2] } else { j.legs[1][2] };
            let q = |v: [f32; 3]| (x + v[0], y - v[1]);
            if act == Act::Chop {
                p.blob(x + 63., y - 9., 13., 11., 0xb98549);
                p.blob(x + 63., y - 15., 13., 5., 0xe0ad6b);
            }
            ink(&mut p, 2.2);
            rig::draw(&mut p, x, y, act, t, 0.18, &LOOK);
            plain(&mut p);
            if i == hot { let (a, b, c) = (q(foot), q(j.hip), q(j.head)); let e = (c.0 + (c.0 - b.0) * 0.45, c.1 + (c.1 - b.1) * 0.45); p.limb(&[a, b, q(j.chest), e], 3.4, 0xe0389a); }
        }
    }
    p
}

fn cast(t: f32) -> Pen {
    // 3.6 s loop: every action repeats a whole number of times
    let (secs, w, h) = (3.6, 900., 484.);
    let mut p = page(w, h, PAPER);
    p.rect(-9., 158., w + 18., 6., 0xe0d6c2);
    p.rect(-9., 312., w + 18., 6., 0xe0d6c2);
    p.rect(-9., 466., w + 18., 6., 0xe0d6c2);
    for (i, act) in Act::ALL.into_iter().filter(|a| *a != Act::Idle).enumerate() {
        let (x, y) = (112. + (i % 4) as f32 * 225., 158. + (i / 4) as f32 * 154.);
        let each = if act.loops() { act.seconds() } else { act.seconds() + 0.25 };
        let n = (secs / each).round();
        let u = (t * n).fract();
        let k = if act.loops() { u } else { (u * each / act.seconds()).min(1.) };
        plain(&mut p);
        let hop = (act.pose(k).hip[1] - 40.).max(0.);
        p.glow(x + 4. + act.pose(k).hip[0], y + 2., 30. - hop * 0.3, 6., 0x2a2048, 0.5);
        if act == Act::Throw && k >= 0.55 {
            // the ball leaves from the hand, along the arm, and falls
            let a = rig::solve(&act.pose(0.55)).arms[1][2];
            let s = (k - 0.55) * 2.6;
            let (bx, by) = (x + a[0] + 2. + s * 190., y - a[1] - 3. - s * 40. + s * s * 90.);
            if bx < x + 112. { ink(&mut p, 2.2); p.blob(bx, by.min(y - 7.), 7., 7., 0xf0b541); plain(&mut p); }
        }
        ink(&mut p, 2.2);
        if act == Act::Chop { p.blob(x + 63., y - 9., 13., 11., 0xb98549); }
        if act == Act::Lift && act.item(k) == rig::Item::None { let g = rig::solve(&act.pose(0.36)).arms[1][2]; p.rect(x + g[0] - 5., y - g[1] - 13., 22., 20., 0xc9935a); }
        rig::draw(&mut p, x, y, act, k, 0.12, &LOOK);
    }
    p
}

/// The same trip four times: constant speed, eased, with wind-up and overshoot, and with weight.
fn spacing(t: f32) -> Pen {
    let (w, h) = (900., 330.);
    let mut p = page(w, h, PAPER);
    let (x0, x1) = (90., 800.);
    let tt = ((t * 1.25) - 0.1).clamp(0., 1.);
    let back = |k: f32| -> f32 { if k < 0.28 { -0.07 * (k / 0.28 * PI / 2.).sin() } else { let u = (k - 0.28) / 0.72; let c = 1.4; let v = u - 1.; mixf(-0.07, 1., 1. + (c + 1.) * v * v * v + c * v * v) } };
    let ways: [(u32, &dyn Fn(f32) -> f32); 4] = [(0x9a96a8, &|k| k), (0x3f7fb5, &|k| k * k * k * (k * (k * 6. - 15.) + 10.)), (0x4f9d69, &back), (0xe2574c, &back)];
    for (i, (c, f)) in ways.into_iter().enumerate() {
        let y = 62. + i as f32 * 72.;
        plain(&mut p);
        p.rect(20., y + 21., w - 40., 3., 0xd8cdb8);
        // the marks are where it was at equal times: close is slow, wide is fast
        for m in 0..=14 { let x = x0 + (x1 - x0) * f(m as f32 / 14.); p.blob(x, y + 30., 2.6, 2.6, c); }
        let x = x0 + (x1 - x0) * f(tt);
        let v = (f((tt + 0.02).min(1.)) - f((tt - 0.02).max(0.))) / 0.04;
        let (sx, sy) = if i < 3 { (1., 1.) } else { let k = if tt < 0.28 && tt > 0. { -0.24 * (tt / 0.28 * PI).sin() } else { (v.abs() * 0.13).min(0.36) }; (1. + k, 1. / (1. + k)) };
        p.glow(x + 5., y + 22., 24. * sx, 5., 0x2a2048, 0.5);
        ink(&mut p, 2.2);
        p.blob(x, y + 21. - 20. * sy, 20. * sx, 20. * sy, c);
        plain(&mut p);
        let look = (v * 2.).clamp(-3., 6.);
        for e in [-5., 5.] { p.blob(x + (e + look) * sx, y + 21. - 23. * sy, 2.2, 3.2, NIGHT); }
    }
    p
}
fn mixf(a: f32, b: f32, k: f32) -> f32 { a + (b - a) * k }

fn main() {
    let mut args = std::env::args().skip(1);
    let docs = args.next().expect("docs folder");
    for (name, p) in [("draw2d", draw2d()), ("sprites", sprites()), ("scenes", scenes()), ("actions", actions())] { p.pm.save_png(format!("{docs}/{name}.png")).unwrap(); }
    let Some(frames) = args.next() else { return };
    let run = |name: &str, n: usize, f: &dyn Fn(f32) -> Pen| {
        let dir = format!("{frames}/{name}");
        std::fs::create_dir_all(&dir).unwrap();
        for i in 0..n { f(i as f32 / n as f32).pm.save_png(format!("{dir}/{i:02}.png")).unwrap(); }
    };
    run("cast", 54, &cast);
    run("spacing", 36, &spacing);
    // five strides make the loop; the far layers do not repeat in that distance, so the end fades into the start
    run("parallax", 60, &|t| {
        let at = |cam: f32| { let mut p = page(720., 300., 0); View { w: 720., h: 300., cam, t, l: DUSK }.draw(&mut p, None, true); p };
        let mut p = at(200. + t * 300.);
        let fade = (t - 0.8) / 0.2;
        if fade > 0. { p.pm.draw_pixmap(0, 0, at(-100. + t * 300.).pm.as_ref(), &tiny_skia::PixmapPaint { opacity: fade, ..Default::default() }, tiny_skia::Transform::identity(), None); }
        p
    });
}
