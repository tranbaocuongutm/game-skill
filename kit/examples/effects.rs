//! Effects in use: `cargo run --release --example effects -- <frames dir> [scale of skill and talk]` writes attacks/, skill/, talk/ and popups/.
use game_kit::{fx::{self, crescent, part, ring, sparks, star}, pen::{shade, Pen}, px::{rnd, Px}, rig::{self, Act, Look, LOOK, VIEWS}, scene::{ink, mix, plain, View, DAY}};
use std::f32::consts::{PI, TAU};
use tiny_skia::{Pixmap, PixmapPaint, Transform};

const SIDE: f32 = VIEWS[2].1;
const FOE: Look = Look { shirt: 0x6a4aa8, legs: 0x2f2a4a, skin: 0xe8b890, hair: 0xe8e0d0, scarf: 0x3fd0c0 };

/// Letters of the small pixel font, as squares of size `k`.
fn words(p: &mut Pen, x: f32, y: f32, s: &str, k: f32, c: u32) {
    let mut t = Px::new((s.len() as i32 * 4).max(1), 5, 0); t.text(0, 0, s, 1);
    for j in 0..5 { let mut i = 0; while i < t.w { let a = i; while i < t.w && t.get(i, j) == 1 { i += 1; } if i > a { p.rect(x + a as f32 * k, y + j as f32 * k, (i - a) as f32 * k + 0.2, k + 0.2, c); } i += 1; } }
}
fn outlined(p: &mut Pen, x: f32, y: f32, s: &str, k: f32, c: u32, edge: u32) { let x = x - s.len() as f32 * 2. * k; for (a, b) in [(-1., 0.), (1., 0.), (0., -1.), (0., 1.2), (1., 1.2), (-1., 1.2)] { words(p, x + a * k * 0.8, y + b * k * 0.8, s, k, edge); } words(p, x, y, s, k, c); }
/// Past the goal, then back: how anything should pop up.
fn pop(t: f32) -> f32 { let t = t.clamp(0., 1.); 1. - (-6. * t).exp() * (t * 11.).cos() * (1. - t) }
fn soft(p: &mut Pen, x: f32, y: f32, w: f32, h: f32, r: f32, c: u32) { if w < 2. * r || h < 2. * r { return; } let mut v = vec![]; for (a, cx, cy) in [(PI, x + r, y + r), (PI * 1.5, x + w - r, y + r), (0., x + w - r, y + h - r), (PI * 0.5, x + r, y + h - r)] { for i in 0..=5 { let q = a + i as f32 * PI / 10.; v.push((cx + q.cos() * r, cy + q.sin() * r)); } } p.shape(&v, false, c); }
/// Draw a figure on its own page so it can be mirrored, tinted or flashed.
#[allow(clippy::too_many_arguments)]
fn figure(p: &mut Pen, scale: f32, x: f32, y: f32, k: f32, flip: bool, act: Act, t: f32, look: &Look, white: f32) {
    let mut q = Pen::new("fig", 170., 200., scale * k);
    rig::draw(&mut q, 75., 178., act, t, SIDE, look);
    if white > 0. { for c in q.pm.data_mut().chunks_exact_mut(4) { let a = c[3] as f32; for v in &mut c[..3] { *v = (*v as f32 + (a - *v as f32) * white) as u8; } } }
    let s = scale * k; let m = if flip { -1. } else { 1. };
    p.pm.draw_pixmap(0, 0, q.pm.as_ref(), &PixmapPaint::default(), Transform::from_row(m, 0., 0., 1., x * scale - m * 75. * s, y * scale - 178. * s), None);
}

/// Sixteen effects on one page. Each cell: wind-up, release, hit, recovery.
fn attacks(t: f32, _: f32) -> Pen {
    let (w, h) = (240., 150.);
    let mut page = Pen::new("attacks", w * 4., h * 4., 1.);
    for (n, name) in fx::ALL.iter().enumerate() {
        let mut p = Pen::new("cell", w, h, 1.); plain(&mut p);
        let (i, j) = (n % 4, n / 4);
        let back = if (i + j) % 2 == 0 { 0x2b2647 } else { 0x322c52 };
        p.rect(-2., -2., w + 4., h + 4., back); p.rect(-2., 128., w + 4., 30., shade(back, 0.09)); p.glow(150., 128., 100., 40., 0x8a7fd0, 0.14);
        let t = (t + n as f32 * 0.027).fract();
        let (act, go) = match *name { "slash" | "thrust" => (Act::Slash, 0.44), "smash" => (Act::Chop, 0.56), "punch" => (Act::Punch, 0.4), "volley" | "bomb" => (Act::Throw, 0.55), _ => (Act::Cast, 0.57) };
        let start = 0.2; // when the effect leaves the hand, in the time of the cell
        let k = if t < start { t / start * go } else { go + (t - start) / (0.62 - start) * (1. - go) }.min(1.);
        let e = (t - start) / (0.96 - start);
        let own = matches!(*name, "shield" | "heal");
        let (me, foe) = if own { (96., 400.) } else if matches!(*name, "slash" | "punch" | "smash") { (104., 164.) } else { (50., 184.) };
        let from = if act == Act::Cast { (me + 36., 82.) } else { (me + 30., 70.) };
        let to = if own { (me, 90.) } else { (foe, 88.) };
        // the moment of the hit is what the victim answers to
        let land = match *name { "bomb" => 0.3, "fire" => 0.32, "volley" => 0.24, "poison" => 0.26, "ice" => 0.22, "beam" => 0.17, "lightning" => 0.06, "wind" => 0.24, "gravity" => 0.2, _ => 0.02 };
        let hurt = (e - land) / 0.5;
        if act == Act::Cast && t < start { let q = t / start; p.glow(me - 2., 92., 26. * q, 26. * q, 0xffffff, 0.35 * q); for i in 0..8 { let z = (q * 1.6 + rnd(i, 0, 2)).fract(); let a = rnd(i, 1, 2) * TAU; p.blob(me - 2. + a.cos() * 34. * (1. - z), 92. + a.sin() * 34. * (1. - z), 2.6 * z, 2.6 * z, 0xffffff); } }
        let shake = if e > land && e < land + 0.16 { (e * 190.).sin() * 3.4 } else { 0. };
        if !own {
            p.glow(foe, 130., 30., 6., 0x120d24, 0.6);
            let v = if hurt > 0. && hurt < 1. { hurt } else { 0. };
            figure(&mut p, 1., foe + if hurt >= 1. { 0. } else { shake }, 130., 1., true, if v > 0. { Act::Hurt } else { Act::Idle }, if v > 0. { (v * 0.9).min(0.6) * if v > 0.7 { (1. - v) / 0.3 } else { 1. } } else { t }, &FOE, if hurt > 0. && hurt < 0.16 { 0.9 } else { 0. });
        }
        p.glow(me, 130., 30., 6., 0x120d24, 0.6);
        let first = matches!(*name, "heal" | "wind");
        if first { fx::draw(&mut p, name, from, to, 130., e); }
        figure(&mut p, 1., me, 130., 1., false, act, k, &LOOK, 0.);
        if !first || *name == "wind" { fx::draw(&mut p, name, from, to, 130., e); }
        if hurt > 0. && hurt < 1.3 && !own { let y = 40. - 14. * pop(hurt * 1.6); let s = 2.6 * pop(hurt * 3.) * (1. - part(hurt, 1., 1.3)); if s > 0.3 { outlined(&mut p, foe, y, ["128", "87", "214", "64", "92", "176", "143", "118", "231", "75", "305", "97", "12", "264", "", ""][n], s, 0xfff2b0, 0x3a1f2c); } }
        plain(&mut p); words(&mut p, 9., 9., &name.to_uppercase(), 2., 0xcfc8ee);
        page.pm.draw_pixmap((i as f32 * w) as i32, (j as f32 * h) as i32, p.pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }
    page
}

fn stage(p: &mut Pen, dark: f32) {
    plain(p);
    let c = |v| mix(v, 0x0c0820, dark);
    for i in 0..60 { p.rect(-9., i as f32 * 4. - 4., 500., 5., c(mix(0x33305f, 0xe8867a, (i as f32 / 50.).min(1.)))); }
    p.blob(350., 116., 40., 40., c(0xffe9b8));
    for (x, w, h) in [(60., 210., 92.), (430., 230., 104.), (240., 190., 54.)] { p.shape(&[(x - w / 2., 206.), (x - w * 0.2, 206. - h * 0.8), (x, 206. - h), (x + w * 0.22, 206. - h * 0.62), (x + w / 2., 206.)], false, c(0x6a4a80)); }
    p.rect(-9., 200., 500., 80., c(0x5a4a78)); for i in 0..5 { p.rect(-9., 204. + (i * i) as f32 * 4., 500., 1.5, c(0x453863)); } for i in -9..10 { let x = i as f32; p.limb(&[(240. + x * 24., 201.), (240. + x * 62., 275.)], 1.6, c(0x453863)); }
}

/// One skill from the press of a button to the smoke: 6 seconds.
fn skill(t: f32, s: f32) -> Pen {
    let mut p = Pen::new("skill", 480., 270., s);
    let (me, foe, ground) = (130., 352., 236.);
    let charge = part(t, 0.1, 0.36); let cut = part(t, 0.36, 0.52); let go = part(t, 0.54, 0.6); let hit = part(t, 0.6, 0.86);
    let dark = (part(t, 0.1, 0.16) * (1. - part(t, 0.78, 0.86))) * 0.62;
    stage(&mut p, dark);
    // the circle writes itself round the feet, then turns
    let k = if t > 0.1 && t < 0.6 { pop(charge * 2.) } else { 0. } * (1. - go);
    if k > 0.02 {
        let spin = t * 9.;
        p.glow(me, ground, 92. * k, 34. * k, 0xffb02e, 0.55);
        for (r, w) in [(74., 3.4), (62., 1.6), (30., 2.)] { ring(&mut p, (me, ground), r * k, r * k * 0.3, w, 0xffd98a); }
        for i in 0..12 { let a = spin + i as f32 * TAU / 12.; let (x, y) = (me + a.cos() * 68. * k, ground + a.sin() * 20.4 * k); p.shape(&[(x - 3., y), (x, y - 2.4), (x + 3., y), (x, y + 2.4)], false, 0xffffff); }
        for i in 0..3 { let f = |i: i32| { let a = -spin * 0.6 + i as f32 * TAU / 3.; (me + a.cos() * 60. * k, ground + a.sin() * 18. * k) }; p.limb(&[f(i), f(i + 1)], 2.4, 0xffb02e); }
        for i in 0..26 { let z = (charge * 3. + rnd(i, 0, 5)).fract(); let a = rnd(i, 1, 5) * TAU; let r = 110. * (1. - z); let q = 4.4 * z * charge.sqrt(); p.blob(me - 6. + a.cos() * r, ground - 44. + a.sin() * r * 0.8, q, q, if i % 3 == 0 { 0xffffff } else { 0xffb02e }); }
        for i in 0..9 { let x = me - 48. + i as f32 * 12.; let h = (30. + rnd(i, (t * 60.) as i32 / 2, 5) * 70.) * charge; p.shape(&[(x - 2.4, ground), (x, ground - h), (x + 2.4, ground)], false, 0xffd98a); }
    }
    let shake = if hit > 0. && hit < 0.45 { (1. - hit / 0.45) * 9. } else { 0. };
    let (sx, sy) = ((t * 760.).sin() * shake, (t * 930.).cos() * shake * 0.6);
    // the leap: through, not to. Copies are left where the body has been
    let x = |g: f32| me + (foe + 62. - me) * (1. - (1. - g).powi(3));
    let back = part(t, 0.86, 0.97);
    p.glow(foe, ground + 2., 40., 8., 0x120d24, 0.6);
    let v = part(t, 0.61, 0.9);
    figure(&mut p, s, foe + sx * 1.4, ground, 1.25, true, if v > 0. && v < 1. { Act::Hurt } else { Act::Idle }, if v > 0. { if v < 0.7 { v * 0.86 } else { 0.6 * (1. - v) / 0.3 } } else { t * 3. % 1. }, &FOE, if hit > 0. && hit < 0.1 { 1. } else { 0. });
    if go <= 0. {
        figure(&mut p, s, me + if charge > 0.6 { (t * 700.).sin() * 0.8 } else { 0. }, ground, 1.25, false, if t < 0.1 { Act::Idle } else { Act::Slash }, if t < 0.1 { t * 2. } else { 0.32 * (charge * 2.5).min(1.) }, &LOOK, 0.);
    } else if back <= 0. || back >= 1. {
        if go < 1. { for i in 1..5 { let g = go - i as f32 * 0.16; if g > 0. { figure(&mut p, s, x(g), ground, 1.25, false, Act::Slash, 0.5, &Look { shirt: 0xffd98a, legs: 0xffb02e, skin: 0xfff2c8, hair: 0xffb02e, scarf: 0xff8a2e }, 0.5 - i as f32 * 0.1); } } }
        figure(&mut p, s, if back >= 1. { me } else { x(go) }, ground, 1.25, false, if back >= 1. { Act::Idle } else { Act::Slash }, if back >= 1. { 0. } else { 0.5 + 0.2 * hit }, &LOOK, 0.);
    } else {
        // hops back; the path is an arc, and it is seen
        let g = back; figure(&mut p, s, x(1.) + (me - x(1.)) * g, ground - 8. * (g * PI).sin(), 1.25, false, Act::Jump, 0.24 + 0.5 * g, &LOOK, 0.);
    }
    plain(&mut p);
    if go > 0. && hit < 0.3 { let w = 15. * (1. - part(hit, 0., 0.3)); let y = ground - 46.; for (k, c) in [(1.6, 0xff8a2e), (1., 0xffe27a), (0.5, 0xffffff)] { let w = w * k; p.shape(&[(me, y), (foe, y - w), (me + (foe + 90. - me) * go, y), (foe, y + w)], false, c); } }
    if hit > 0. {
        let c = (foe + sx, ground - 50. + sy);
        for (i, (a, b)) in [(-2.7f32, 0.5f32), (2.6, -0.6), (-0.9, 2.4)].into_iter().enumerate() { let q = part(hit, i as f32 * 0.1, 0.42 + i as f32 * 0.1); if q > 0. && q < 1. { let (h, l) = (1. - (1. - q).powi(4), part(q, 0.15, 1.)); for (w, o, col) in [(38., 0., 0xff7a2e), (25., -2., 0xffe27a), (12., -5., 0xffffff)] { crescent(&mut p, c, 82. + o, 0.9, a + (b - a) * l, a + (b - a) * h, w * (1. - q * 0.6), col); } } }
        for (i, z) in [part(hit, 0., 0.35), part(hit, 0.16, 0.6)].into_iter().enumerate() { if z > 0. && z < 1. { ring(&mut p, (c.0, ground), 20. + 150. * z.sqrt(), 6. + 34. * z.sqrt(), 12. * (1. - z), [0xffffff, 0xffd98a][i]); } }
        star(&mut p, c, 74. * (1. - part(hit, 0., 0.26)), 11, 0.4, 0.3, 0xffffff);
        sparks(&mut p, c, hit * 1.1, 34, 170., 8., 90., 4, &[0xffffff, 0xffd23f, 0xff8a2e, 0xe2402a]);
        for (i, n) in ["342", "418", "1280"].iter().enumerate() { let z = part(hit, 0.05 + i as f32 * 0.17, 0.62 + i as f32 * 0.17); if z > 0. && z < 1. { let big = if i == 2 { 6.4 } else { 3.8 }; let k = big * pop(z * 3.2) * (1. - part(z, 0.88, 1.)); outlined(&mut p, foe + [-66., 60., 0.][i], ground - 112. - [0., 8., 40.][i] - 12. * z, n, k, [0xffffff, 0xffffff, 0xffd23f][i], 0x5a1f2c); } }
    }
    // cut-in: the picture stops and says who is about to do this
    if cut > 0. && cut < 1. {
        plain(&mut p);
        let open = pop(cut * 5.).min(1.05) * (1. - part(cut, 0.86, 1.)); let (y, h) = (128., 62. * open);
        p.shape(&[(-9., y + 20. - h), (489., y - 20. - h), (489., y - 20. + h), (-9., y + 20. + h)], false, 0xffffff); let h = (h - 4.).max(0.); p.shape(&[(-9., y + 20. - h), (489., y - 20. - h), (489., y - 20. + h), (-9., y + 20. + h)], false, 0xe2502f);
        for i in 0..34 { let z = (cut * 4. + rnd(i, 0, 6)).fract(); let yy = (rnd(i, 1, 6) - 0.5) * 2. * h * 0.94; let xx = 560. - 700. * z; let l = 60. + rnd(i, 2, 6) * 110.; let f = |x: f32| y + 20. - 40. * (x + 9.) / 498. + yy; p.limb(&[(xx, f(xx)), (xx + l, f(xx + l))], 1.4 + rnd(i, 3, 6) * 3., if i % 3 == 0 { 0xffd98a } else { 0xff8a5a }); }
        if open > 0.5 {
            // only the band shows the face
            let mut q = Pen::new("face", 480., 270., s); rig::draw(&mut q, 84., 168., Act::Slash, 0.38, 0.5, &LOOK);
            let k = 2.3; let mut m = tiny_skia::Mask::new(p.pm.width(), p.pm.height()).unwrap(); let mut b = tiny_skia::PathBuilder::new();
            for (n, (a, c)) in [(-9., y + 20. - h), (489., y - 20. - h), (489., y - 20. + h), (-9., y + 20. + h)].into_iter().enumerate() { if n == 0 { b.move_to(a * s, c * s); } else { b.line_to(a * s, c * s); } } b.close();
            m.fill_path(&b.finish().unwrap(), tiny_skia::FillRule::Winding, true, Transform::identity());
            let slide = -96. + 10. * cut - 160. * (1. - part(cut, 0., 0.2)).powi(3);
            p.pm.draw_pixmap(0, 0, q.pm.as_ref(), &PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() }, Transform::from_row(k, 0., 0., k, slide * s, -78. * s), Some(&m));
            plain(&mut p); outlined(&mut p, 318. - 14. * cut, 100., "RISING SUN", 6.4, 0xffffff, 0x6a1a1c); outlined(&mut p, 330. - 20. * cut, 142., "SWORD ART  LV.5", 2.8, 0xffd98a, 0x6a1a1c);
        }
    }
    if hit > 0. && hit < 0.05 { p.rect(-9., -9., 500., 290., 0xffffff); }
    // interface: the bar drops at once, its pale shadow follows
    plain(&mut p);
    let fall = part(t, 0.61, 0.64); let late = part(t, 0.76, 0.88); let refill = part(t, 0.985, 1.);
    for (x, w, now, was, name) in [(16., 150., 0.8, 0.8, "KAI"), (314., 150., 0.92 - 0.62 * fall + 0.62 * refill, 0.92 - 0.62 * late + 0.62 * refill, "WARDEN")] { p.rect(x, 22., w, 11., 0x1a1230); p.rect(x + 2., 24., (w - 4.) * was, 7., 0xfff0c8); p.rect(x + 2., 24., (w - 4.) * now, 7., if now > 0.4 { 0x5fd07a } else { 0xff5a3a }); words(&mut p, x, 11., name, 1.7, 0xffffff); }
    for i in 0..4 {
        let x = 210. + i as f32 * 34.; let press = if i == 1 { 2.6 * (1. - part(t, 0.09, 0.14)) * f32::from(u8::from(t > 0.06)) } else { 0. };
        soft(&mut p, x - press, 4. + press * 0.4 + 236. - 2., 30. + press * 2., 30., 6., if i == 1 && t > 0.06 && t < 0.14 { 0xffffff } else { 0x1a1230 }); soft(&mut p, x + 2., 240., 26., 26., 5., [0x3f86c9, 0xe2502f, 0x3fa97a, 0x8a5fd0][i]);
        let c = (x + 15., 253.); match i { 0 => crescent(&mut p, c, 10., 1., -2.6, 0.9, 6., 0xffffff), 1 => star(&mut p, c, 10., 8, 0.5, t * 6., 0xffe27a), 2 => { p.rect(c.0 - 8., c.1 - 2.5, 16., 5., 0xffffff); p.rect(c.0 - 2.5, c.1 - 8., 5., 16., 0xffffff); } _ => ring(&mut p, c, 9., 9., 4., 0xffffff) }
        if i == 1 && t > 0.14 { let left = 1. - part(t, 0.14, 0.97); if left > 0.01 { let n = (left * 24.).ceil() as i32; let mut v = vec![c]; for k in 0..=n { let a = -PI / 2. - (k as f32 / 24.).min(left) * TAU; v.push((c.0 + a.cos().clamp(-0.72, 0.72) * 18., c.1 + a.sin().clamp(-0.72, 0.72) * 18.)); } p.shape(&v, false, 0x3a2438); words(&mut p, c.0 - 3., c.1 - 5., &format!("{}", (left * 6.).ceil() as i32), 2., 0xffffff); } else { ring(&mut p, c, 15. + 10. * part(t, 0.97, 1.), 15. + 10. * part(t, 0.97, 1.), 3., 0xffffff); } }
    }
    p
}

/// Talk: who speaks, letters arriving, a feeling, a choice, the answer.
fn talk(t: f32, s: f32) -> Pen {
    let mut p = Pen::new("talk", 480., 270., s);
    View { w: 480., h: 270., cam: 30., t, l: DAY }.draw(&mut p, None, false);
    let (a, b, y) = (150., 318., 234.);
    let other = Look { shirt: 0xf2c14e, scarf: 0x3fa39a, hair: 0xe9e2d6, ..LOOK };
    let turn = part(t, 0.3, 0.52); let glad = part(t, 0.76, 0.98);
    let nod = |on: bool| if on { (t * 95.).sin() * 0.9 } else { 0. };
    let one = t > 0.03 && t < 0.3; let two = turn > 0. && turn < 1.;
    figure(&mut p, s, a, y + nod(one), 1.1, false, Act::Idle, (t * 4.).fract(), &LOOK, 0.);
    let hop = if glad > 0. && glad < 0.5 { (glad * 4. * PI).sin().abs() * 13. } else { 0. };
    figure(&mut p, s, b, y + nod(two) - hop, 1.1, true, Act::Idle, (t * 4. + 0.4).fract(), &other, 0.);
    // letters come one by one and stop a little at a comma or full stop
    let typed = |s: &str, k: f32| -> String { let cost = |c: char| if c == ',' || c == '.' { 7. } else { 1. }; let all: f32 = s.chars().map(cost).sum(); let mut left = k * all; s.chars().take_while(|c| { left -= cost(*c); left >= 0. }).collect() };
    let bubble = |p: &mut Pen, x: f32, tail: f32, open: f32, lines: [&str; 2], k: f32| {
        if open <= 0.03 { return; }
        // it grows out of the mouth of the one who speaks
        let (w, h) = (212. * open, 54. * open); let (cx, cy) = (tail + (x - tail) * open, 128. - 45. * open);
        ink(p, 2.4); p.shadow = false; soft(p, cx - w / 2., cy - h / 2., w, h, (12. * open).max(1.), 0xfffaf0); p.shape(&[(tail - 10. * open, cy + h / 2. - 2.), (tail + 8. * open, cy + h / 2. - 2.), (tail + (tail - x).signum() * 2., cy + h / 2. + 15. * open)], false, 0xfffaf0); plain(p); p.rect(tail - 9. * open, cy + h / 2. - 4.4, 16. * open, 4., 0xfffaf0);
        if open > 0.85 { let n = lines[0].len() as f32 / (lines[0].len() + lines[1].len()) as f32; words(p, cx - w / 2. + 15., cy - 15., &typed(lines[0], (k / n).min(1.)), 2., 0x33291f); words(p, cx - w / 2. + 15., cy + 4., &typed(lines[1], ((k - n) / (1. - n)).clamp(0., 1.)), 2., 0x33291f); if k >= 1. { let d = (t * 60.).sin() * 1.6; p.shape(&[(cx + w / 2. - 19., cy + h / 2. - 14. + d), (cx + w / 2. - 9., cy + h / 2. - 14. + d), (cx + w / 2. - 14., cy + h / 2. - 8. + d)], false, 0xe2502f); } }
    };
    let open = |a: f32, b: f32| pop(part(t, a, a + 0.045)) * (1. - part(t, b - 0.02, b));
    bubble(&mut p, 160., a + 14., if t > 0.03 { open(0.03, 0.3) } else { 0. }, ["THE LAMP IS OUT, AGAIN.", "CAN YOU FIX IT?"], part(t, 0.07, 0.22));
    let feel = |p: &mut Pen, x: f32, k: f32, what: u8| { if k <= 0.03 { return; } let y = 98.; ink(p, 2.4); p.shadow = false; p.blob(x, y, 17. * k, 16. * k, 0xfffaf0); plain(p); match what { 0 => { p.rect(x - 2.6 * k, y - 10. * k, 5.2 * k, 12. * k, 0xe2502f); p.rect(x - 2.6 * k, y + 5. * k, 5.2 * k, 5. * k, 0xe2502f); } _ => { let r = 6. * k; for d in [-1., 1.] { p.blob(x + d * r * 0.72, y - r * 0.4, r * 0.9, r * 0.9, 0xe2502f); } p.shape(&[(x - r * 1.5, y), (x + r * 1.5, y), (x, y + r * 1.7)], false, 0xe2502f); } } };
    if t > 0.215 { feel(&mut p, b, pop(part(t, 0.215, 0.26)) * (1. - part(t, 0.285, 0.3)), 0); }
    bubble(&mut p, 312., b - 14., if t > 0.3 { open(0.3, 0.52) } else { 0. }, ["I CAN. BUT THE ROAD", "IS LONG AT NIGHT."], part(t, 0.34, 0.47));
    // the choice: options come in turn, the pointer moves, the chosen one answers
    let c = part(t, 0.52, 0.76); if c > 0. && c < 1. { for (i, line) in ["COME WITH ME", "WAIT TILL DAWN", "NEVER MIND"].iter().enumerate() {
        let k = pop(part(c, i as f32 * 0.09, i as f32 * 0.09 + 0.22)) * (1. - part(c, 0.9, 1.)); let sel = usize::from(c < 0.42 && c > 0.3 || c >= 0.42 && c < 0.56) == i; let done = c > 0.7 && i == 0; if k < 0.05 || c <= i as f32 * 0.09 { continue; }
        let (w, x, y) = (170. * k + if sel { 8. } else { 0. }, 234., 34. + i as f32 * 29.); ink(&mut p, 2.4); p.shadow = false; soft(&mut p, x - w / 2., y - 12., w, 25., 9., if done && (c * 90.) as i32 % 2 == 0 { 0xffffff } else if sel { 0xffd257 } else { 0xfffaf0 }); plain(&mut p);
        if k > 0.8 { words(&mut p, x - 52., y - 5., line, 2., 0x33291f); if sel { let d = (t * 70.).sin() * 1.6; p.shape(&[(x - 72. + d, y - 6.), (x - 62. + d, y), (x - 72. + d, y + 6.)], false, 0xe2502f); } } } }
    if glad > 0. { feel(&mut p, b, pop(glad * 6.) * (1. - part(glad, 0.86, 1.)), 1); for i in 0..5 { let z = part(glad, i as f32 * 0.1, 0.6 + i as f32 * 0.08); if z > 0. && z < 1. { star(&mut p, (b - 42. + i as f32 * 21., 122. - 50. * z), 6.5 * (z * PI).sin(), 4, 0.36, z, 0xffd23f); } } }
    p
}

/// The small rewards: numbers, a level, an item, coins that fly home.
fn popups(t: f32, _: f32) -> Pen {
    let (w, h) = (240., 150.);
    let mut p = Pen::new("popups", w * 4., h, 1.); plain(&mut p);
    for i in 0..4 { p.rect(i as f32 * w - 1., -2., w + 2., h + 4., if i % 2 == 0 { 0x2b2647 } else { 0x322c52 }); }
    for (i, (n, c, k)) in [("24", 0xffffff, 3.), ("MISS", 0x9a94b8, 2.6), ("96!", 0xffd23f, 5.), ("+40", 0x7fe08a, 3.4)].into_iter().enumerate() { let z = ((t * 2. + 0.75 - i as f32 * 0.25).rem_euclid(1.)) / 0.8; if z < 1. { let y = 92. - 52. * (1. - (1. - z).powi(2)) + if i == 1 { 0. } else { 16. * z * z }; let k = k * pop(z * 3.4) * (1. - part(z, 0.82, 1.)); if k > 0.3 { outlined(&mut p, 42. + i as f32 * 52., y + if i == 2 { (z * 80.).sin() * 2. * (1. - z) } else { 0. }, n, k, c, 0x14102a); } } }
    let (x, y) = (w * 1.5, 132.); let k = part(t, 0.06, 0.8); figure(&mut p, 1., x, y, 0.9, false, if k > 0.05 && k < 0.5 { Act::Jump } else { Act::Idle }, if k > 0.05 && k < 0.5 { (k - 0.05) / 0.45 } else { t }, &LOOK, if k > 0. && k < 0.08 { 1. } else { 0. });
    plain(&mut p); if k > 0. && k < 1. { for i in 0..3 { let z = part(k, i as f32 * 0.12, 0.5 + i as f32 * 0.12); if z > 0. && z < 1. { ring(&mut p, (x, y - z * 84.), 36., 9., 5. * (z * PI).sin(), 0xffd23f); } } for i in 0..10 { let z = (k * 1.5 + rnd(i, 0, 3)).fract(); star(&mut p, (x - 48. + rnd(i, 1, 3) * 96., y - z * 100.), 6. * (z * PI).sin() * (1. - part(k, 0.8, 1.)), 4, 0.34, z, 0xffe9a0); } let q = 4. * pop(k * 3.) * (1. - part(k, 0.88, 1.)); outlined(&mut p, x, 12., "LEVEL UP!", q, 0xffd23f, 0x7a2f1c); }
    // item: rises, stops, turns in the light
    let (x, k) = (w * 2.5, part(t, 0.04, 0.9)); if k > 0. && k < 1. { let g = pop(k * 3.) * (1. - part(k, 0.88, 1.)); let y = 118. - 50. * g; for i in 0..10 { let a = i as f32 * TAU / 10. + t * 2.; let r = 62. * g; let f = |o: f32| (x + (a + o).cos() * r, y + (a + o).sin() * r); p.shape(&[(x, y), f(-0.13), f(0.13)], false, 0x5a4a86); } p.blob(x, y, 30. * g, 30. * g, 0x7a68ac); let q = g.max(0.05); ink(&mut p, 2.2); p.limb(&[(x - 4. * q, y + 15. * q), (x + 2. * q, y - 2. * q)], 6. * q, 0x8a5a3c); p.blob(x + 4. * q, y - 9. * q, 13. * q, 11. * q, 0xffc22e); p.blob(x + 4. * q, y - 9. * q, 5. * q, 4.4 * q, 0x7a68ac); plain(&mut p); if g > 0.9 { outlined(&mut p, x, 118., "OLD KEY", 2.8, 0xffffff, 0x14102a); } star(&mut p, (x + 15., y - 20.), 9. * (part(k, 0.3, 0.55) * PI).sin(), 4, 0.28, 0.4, 0xffffff); }
    // coins burst, wait, then fly to the counter, which jumps for each one
    let x0 = w * 3.; let mut got = 0; let mut jump = 0f32;
    for i in 0..9 { let start = 0.3 + i as f32 * 0.045; let q = part(t, start, start + 0.2); if q >= 1. { got += 1; jump = jump.max(1. - (t - start - 0.2) / 0.05); } let b = part(t, 0.04, 0.22); if t > 0.04 && q < 1. { let (cx, cy) = (x0 + 112. + (rnd(i, 0, 4) - 0.5) * 130. * b, 112. - 44. * (b * PI).sin() * (0.6 + rnd(i, 1, 4)) + 10. * rnd(i, 2, 4)); let e = q * q * (3. - 2. * q); let (tx, ty) = (x0 + 38., 26.); let (px, py) = (cx + (tx - cx) * e, cy + (ty - cy) * e * e); let turn = (t * 40. + i as f32).cos().abs().max(0.2); p.blob(px, py, 8. * turn, 8., 0x8a4a1c); p.blob(px, py, 6.4 * turn, 6.4, 0xffc22e); p.blob(px - turn, py - 1.5, 2.6 * turn, 3.4, 0xfff0a0); } }
    let j = 1. + 0.28 * jump.clamp(0., 1.); soft(&mut p, x0 + 20., 11., 104., 30., 14., 0x14102a); p.blob(x0 + 38., 26., 10. * j, 10. * j, 0x8a4a1c); p.blob(x0 + 38., 26., 8. * j, 8. * j, 0xffc22e); words(&mut p, x0 + 58., 26. - 7.5 * j, &format!("{}", 120 + got * 10), 3. * j, 0xffffff);
    if t < 0.12 { star(&mut p, (x0 + 112., 112.), 34. * (1. - t / 0.12), 8, 0.4, 0.3, 0xffffff); }
    p
}

type Reel = (&'static str, usize, fn(f32, f32) -> Pen);
fn main() {
    let dir = std::env::args().nth(1).expect("usage: effects <frames dir> [scale]");
    let scale = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(1.5);
    let all: [Reel; 4] = [("attacks", 36, attacks), ("skill", 84, skill), ("talk", 100, talk), ("popups", 40, popups)];
    let jobs: Vec<(String, f32, fn(f32, f32) -> Pen)> = all.iter().flat_map(|(n, k, f)| { std::fs::create_dir_all(format!("{dir}/{n}")).unwrap(); let dir = &dir; (0..*k).map(move |i| (format!("{dir}/{n}/{i:03}.png"), i as f32 / *k as f32, *f)) }).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| for _ in 0..6 { s.spawn(|| while let Some((path, t, f)) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) { save(&f(*t, scale).pm, path); }); });
}
fn save(p: &Pixmap, path: &str) { p.save_png(path).unwrap(); }
