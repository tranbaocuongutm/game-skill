//! Attack and skill effects as pure functions of time: the same `t` gives the same picture, so they can be drawn
//! live, baked to a sheet, or tested. `t` runs 0..1 from release to gone. See references/effects.md.
//! They thin out and break up instead of fading: that keeps them crisp in a game with flat colours.
use crate::{pen::{shade, Pen}, px::rnd, scene::mix};
use std::f32::consts::{PI, TAU};

type P = (f32, f32);

pub const ALL: [&str; 16] = ["slash", "thrust", "smash", "punch", "volley", "bomb", "fire", "ice", "lightning", "wind", "beam", "water", "poison", "gravity", "shield", "heal"];

fn ease(t: f32) -> f32 { 1. - (1. - t.clamp(0., 1.)).powi(3) }
/// 0 before `a`, 1 after `b`.
pub fn part(t: f32, a: f32, b: f32) -> f32 { ((t - a) / (b - a)).clamp(0., 1.) }
/// Up and down again.
fn bump(t: f32) -> f32 { (t.clamp(0., 1.) * PI).sin() }

fn flat(p: &mut Pen) { (p.line, p.shadow, p.rough) = (0., false, 0.); }

/// A sickle from angle `a` to `b`, thickest near `b`: the trail of a blade.
pub fn crescent(p: &mut Pen, c: P, r: f32, flatten: f32, a: f32, b: f32, w: f32, rgb: u32) {
    if w < 0.4 || (b - a).abs() < 0.05 { return; }
    let f = |k: f32, r: f32| { let q = a + (b - a) * k; (c.0 + q.cos() * r, c.1 + q.sin() * r * flatten) };
    let thick = |k: f32| w * (k.powf(1.4) * (1. - k).powf(0.35) * 1.9).min(1.);
    let mut v: Vec<P> = (0..=22).map(|i| f(i as f32 / 22., r)).collect();
    v.extend((0..=22).rev().map(|i| { let k = i as f32 / 22.; f(k, r - thick(k)) }));
    p.shape(&v, false, rgb);
}
pub fn star(p: &mut Pen, c: P, r: f32, n: usize, inner: f32, turn: f32, rgb: u32) {
    if r < 0.6 { return; }
    let v: Vec<P> = (0..n * 2).map(|i| { let a = i as f32 * PI / n as f32 + turn; let q = if i % 2 == 0 { r * (0.78 + 0.44 * rnd(i as i32, n as i32, 3)) } else { r * inner }; (c.0 + a.cos() * q, c.1 + a.sin() * q) }).collect();
    p.shape(&v, false, rgb);
}
pub fn ring(p: &mut Pen, c: P, rx: f32, ry: f32, w: f32, rgb: u32) {
    if w < 0.5 || rx < 1. { return; }
    // one closed ribbon: out along the rim and back inside it
    let f = |i: usize, k: f32| { let a = i as f32 * TAU / 40.; (c.0 + a.cos() * (rx - k).max(0.), c.1 + a.sin() * (ry - k * ry / rx).max(0.)) };
    let v: Vec<P> = (0..=40).map(|i| f(i, 0.)).chain((0..=40).rev().map(|i| f(i, w))).collect();
    p.shape(&v, false, rgb);
}
fn line(p: &mut Pen, a: P, b: P, w: f32, rgb: u32) { if w > 0.3 { p.limb(&[a, b], w + 1., rgb); } }
/// Pieces thrown out from one point, falling, each shrinking as it goes.
pub fn sparks(p: &mut Pen, c: P, t: f32, n: i32, reach: f32, size: f32, fall: f32, seed: u32, colours: &[u32]) {
    if t <= 0. || t >= 1. { return; }
    for i in 0..n {
        let (a, s) = (rnd(i, 0, seed) * TAU, 0.35 + rnd(i, 1, seed) * 0.65);
        let at = |t: f32| { let d = ease(t) * reach * s; (c.0 + a.cos() * d, c.1 + a.sin() * d * 0.8 + fall * t * t) };
        let (q, o) = (at(t), at((t - 0.09).max(0.)));
        line(p, o, q, size * s * (1. - t), colours[i as usize % colours.len()]);
    }
}
/// Rolling smoke: grows, rises, and breaks into smaller puffs.
fn smoke(p: &mut Pen, c: P, t: f32, r: f32, seed: u32, rgb: u32) {
    if t <= 0. || t >= 1. { return; }
    for i in 0..7 { let a = i as f32 * TAU / 7. + rnd(i, 0, seed); let d = r * (0.35 + 0.75 * ease(t)); let q = r * 0.62 * bump(0.25 + t * 0.75) * (0.6 + 0.5 * rnd(i, 1, seed)); p.blob(c.0 + a.cos() * d, c.1 + a.sin() * d * 0.6 - t * r * 0.7, q, q, if i % 2 == 0 { rgb } else { shade(rgb, -0.18) }); }
}
fn bolt(p: &mut Pen, a: P, b: P, w: f32, seed: u32, rgb: u32) {
    let n = 7;
    let v: Vec<P> = (0..=n).map(|i| { let k = i as f32 / n as f32; let j = if i == 0 || i == n { 0. } else { (rnd(i, 0, seed) - 0.5) * 26. }; (a.0 + (b.0 - a.0) * k + j, a.1 + (b.1 - a.1) * k + j * 0.3) }).collect();
    for (w, c) in [(w * 2.2, rgb), (w, 0xffffff)] { for q in v.windows(2) { line(p, q[0], q[1], w, c); } }
    for i in [2usize, 4] { let q = v[i]; let e = (q.0 + (rnd(i as i32, 1, seed) - 0.5) * 60., q.1 + 18.); line(p, q, e, w * 0.7, rgb); }
}
fn flame(p: &mut Pen, x: f32, y: f32, h: f32, t: f32, seed: i32) {
    for (k, c) in [(1., 0xe2402a), (0.7, 0xff8a2e), (0.4, 0xffe27a)] {
        let s = (t * TAU * 2. + seed as f32 * 1.7).sin() * h * 0.12;
        p.shape(&[(x - h * 0.34 * k, y), (x - h * 0.36 * k, y - h * 0.36 * k), (x + s, y - h * k), (x + h * 0.36 * k, y - h * 0.4 * k), (x + h * 0.34 * k, y), (x, y + h * 0.1)], true, c);
    }
}

/// `from` is the hand or blade that sends it, `to` the middle of the target; `ground` is where its feet are.
pub fn draw(p: &mut Pen, name: &str, from: P, to: P, ground: f32, t: f32) {
    if !(0. ..1.).contains(&t) { return; }
    flat(p);
    let along = |k: f32| (from.0 + (to.0 - from.0) * k, from.1 + (to.1 - from.1) * k);
    match name {
        "slash" => for (i, (a, b, s)) in [(-2.5f32, 0.75f32, 1f32), (2.35, -0.7, 1.12)].into_iter().enumerate() {
            let q = t * 1.25 - i as f32 * 0.24;
            if !(0. ..1.).contains(&q) { continue; }
            // the head of the trail runs ahead, the tail catches up
            let (head, tail) = (ease(q * 3.2), part(q, 0.16, 0.95).powf(0.7));
            let f = |k: f32| a + (b - a) * k;
            let c = (to.0 - 16., to.1);
            for (w, o, rgb) in [(25., 0., 0x3f8fe8), (17., -1.5, 0x9fe4ff), (9., -3., 0xffffff)] { crescent(p, c, 46. * s + o, 0.86, f(tail), f(head), w * (1. - q * 0.55), rgb); }
            sparks(p, to, q * 1.1, 9, 46., 4., 16., 5 + i as u32, &[0xffffff, 0x9fe4ff]);
        },
        "thrust" => for i in 0..3 {
            let q = t * 1.7 - i as f32 * 0.26;
            if !(0. ..1.).contains(&q) { continue; }
            let y = to.1 + [2., -15., 14.][i];
            let (head, tail) = (from.0 + (to.0 + 34. - from.0) * ease(q * 3.), from.0 + (to.0 + 34. - from.0) * part(q, 0.15, 1.).powf(0.8));
            for (w, c) in [(8., 0xff5a7a), (4.4, 0xffd0da), (2., 0xffffff)] { let w = w * (1. - q); p.shape(&[(tail, y), (head - 22., y - w), (head, y), (head - 22., y + w)], false, c); }
            ring(p, (to.0 + 4., y), 5. + 13. * ease(q), 12. + 20. * ease(q), 5. * (1. - q), 0xffd0da);
            sparks(p, (to.0 + 6., y), q, 6, 34., 3.4, 6., 9 + i as u32, &[0xffffff, 0xff8aa0]);
        },
        "smash" => {
            let c = (to.0 - 6., ground);
            // the ground opens first and stays open longest
            for i in 0..9 { let a = -PI + 0.12 + i as f32 * (PI - 0.24) / 8.; let l = (24. + rnd(i, 0, 2) * 40.) * ease(t * 5.); let a = -a; let m = (c.0 + a.cos() * l * 0.55, c.1 + a.sin() * l * 0.13 + rnd(i, 1, 2) * 3.); let w = 5. * (1. - part(t, 0.55, 1.)); line(p, c, m, w, 0x1d1428); line(p, m, (c.0 + a.cos() * l, c.1 + a.sin() * l * 0.2), w * 0.6, 0x1d1428); }
            ring(p, c, 14. + 74. * ease(t * 1.4), 5. + 20. * ease(t * 1.4), 13. * (1. - part(t, 0., 0.7)), 0xffd98a);
            if t < 0.16 { star(p, (c.0, c.1 - 8.), 46. * (1. - t * 3.), 9, 0.36, 0.2, 0xffffff); }
            for i in 0..10 { let (vx, vy, s) = ((rnd(i, 3, 2) - 0.5) * 120., 60. + rnd(i, 4, 2) * 70., 3. + rnd(i, 5, 2) * 6.); let q = t * 1.15; let (x, y) = (c.0 + vx * q, c.1 - vy * q * 1.7 + 190. * q * q); if y < c.1 + 6. { let a = q * 9. + i as f32; let s = s * (1. - part(q, 0.7, 1.1)); let v: Vec<P> = (0..5).map(|k| { let b = a + k as f32 * TAU / 5.; (x + b.cos() * s, y + b.sin() * s) }).collect(); if s > 0.6 { p.shape(&v, false, shade(0x8a6a5a, (i % 3) as f32 * 0.16 - 0.1)); } } }
            for s in [-1., 1.] { smoke(p, (c.0 + s * (20. + 40. * ease(t)), c.1 - 3.), part(t, 0.06, 0.8), 13., 3, 0xc9b49a); }
        }
        "punch" => for i in 0..3 {
            let q = t * 1.8 - i as f32 * 0.32;
            if !(0. ..1.).contains(&q) { continue; }
            let c = (to.0 + [-6., 7., 0.][i], to.1 + [-13., 9., -3.][i]);
            let k = (1. - q).powf(0.6) * if i == 2 { 1.45 } else { 1. };
            for (r, c2) in [(31., 0xe2402a), (23., 0xffb02e), (13., 0xffffff)] { star(p, c, r * k * ease(q * 6. + 0.3), 7 + i, 0.46, i as f32 * 0.4, c2); }
            for j in 0..8 { let a = j as f32 * TAU / 8. + 0.3; let (d, l) = (24. + 34. * ease(q), 12. * (1. - q)); line(p, (c.0 + a.cos() * d, c.1 + a.sin() * d), (c.0 + a.cos() * (d + l), c.1 + a.sin() * (d + l)), 3. * (1. - q), 0xffe9b0); }
        },
        "volley" => for i in 0..4 {
            let start = i as f32 * 0.12;
            let q = part(t, start, start + 0.24);
            if t < start { continue; }
            let end = (to.0 - 4. + rnd(i, 0, 6) * 10., to.1 - 20. + i as f32 * 12.);
            let k = |q: f32| (from.0 + (end.0 - from.0) * q, from.1 + (end.1 - from.1) * q - 26. * (q * PI).sin());
            let (h, b) = (k(q), k((q - 0.05).max(0.)));
            let (dx, dy) = (h.0 - b.0, h.1 - b.1);
            // an arrow that has struck shivers, then drops out of sight by thinning
            let shiver = if q >= 1. { ((t - start) * 90.).sin() * 0.16 * (1. - part(t, start + 0.24, start + 0.5)) } else { 0. };
            let a = (if q >= 1. { 0.32f32 } else { dy.atan2(dx) }) + shiver;
            let w = 3.4 * (1. - part(t, 0.86, 1.));
            let tail = (h.0 - a.cos() * 30., h.1 - a.sin() * 30.);
            if q < 1. { line(p, k((q - 0.28).max(0.)), h, 5., 0x4f7a5a); line(p, k((q - 0.16).max(0.)), h, 3., 0xd8f7c8); }
            line(p, tail, h, w, 0xb9824f);
            if w > 1. { p.shape(&[(h.0 + a.cos() * 7., h.1 + a.sin() * 7.), (h.0 - a.sin() * 4., h.1 + a.cos() * 4.), (h.0 + a.sin() * 4., h.1 - a.cos() * 4.)], false, 0xe9eef5); for s in [-1., 1.] { line(p, tail, (tail.0 - a.cos() * 6. - a.sin() * 5. * s, tail.1 - a.sin() * 6. + a.cos() * 5. * s), w, 0xe2502f); } }
            if q >= 1. { let e = part(t, start + 0.24, start + 0.44); star(p, h, 14. * (1. - e), 5, 0.4, 0.4, 0xffffff); }
        },
        "bomb" => {
            let q = part(t, 0., 0.3);
            if q < 1. {
                let k = |q: f32| (from.0 + (to.0 - from.0) * q, from.1 + (ground - 9. - from.1) * q * q - 46. * (q * PI).sin());
                let c = k(q);
                for i in 1..5 { let o = k((q - i as f32 * 0.05).max(0.)); p.blob(o.0, o.1 - 8., 4. - i as f32 * 0.7, 4. - i as f32 * 0.7, 0x8a86a0); }
                p.blob(c.0, c.1, 9., 9., 0x15121f); p.blob(c.0 - 2.4, c.1 - 2.6, 3., 3., 0x6a6790); star(p, (c.0 + 6., c.1 - 11.), 7., 5, 0.4, q * 20., 0xffd23f);
            } else {
                let e = part(t, 0.3, 1.); let c = (to.0, ground - 26.);
                if e < 0.1 { p.blob(c.0, c.1, 62., 56., 0xffffff); }
                smoke(p, (c.0, c.1 - 4.), part(e, 0.2, 1.), 40., 4, 0x4f4a63);
                for (r, k, col) in [(54., 0.62, 0xd9402a), (42., 0.52, 0xff8a2e), (29., 0.42, 0xffe27a), (15., 0.3, 0xffffff)] { let z = part(e, 0.04, k); if z < 1. && e > 0.04 { star(p, c, r * bump(0.32 + z * 0.68) * 1.05, 11, 0.74, z, col); } }
                ring(p, (c.0, ground), 22. + 80. * ease(e * 1.6), 6. + 20. * ease(e * 1.6), 8. * (1. - part(e, 0., 0.5)), 0xffe9b0);
                sparks(p, c, e * 1.2, 16, 92., 6., 50., 8, &[0xffd23f, 0xff8a2e, 0x2a2438]);
            }
        }
        "fire" => {
            let q = part(t, 0., 0.32);
            if q < 1. {
                let c = along(q);
                for i in (0..9).rev() { let o = along((q - i as f32 * 0.045).max(0.)); let r = 13. - i as f32 * 1.3; p.blob(o.0, o.1 + (i as f32 * 1.4 + t * 60.).sin() * i as f32 * 0.7, r, r * 0.9, [0xffffff, 0xffe27a, 0xffc04a, 0xff8a2e, 0xff8a2e, 0xe2402a, 0xe2402a, 0x9a2430, 0x9a2430][i]); }
                p.blob(c.0 + 2., c.1, 9., 8.4, 0xffe27a); p.blob(c.0 + 4., c.1, 5., 5., 0xffffff);
            } else {
                let e = part(t, 0.32, 1.);
                for (r, k, c) in [(50., 0.5, 0xe2402a), (37., 0.4, 0xff8a2e), (24., 0.32, 0xffe27a)] { let z = part(e, 0., k); if z < 1. { star(p, to, r * bump(0.36 + z * 0.64), 10, 0.62, z * 0.7, c); } }
                for i in 0..6 { let h = 34. * bump(part(e, 0.05 + rnd(i, 1, 2) * 0.12, 0.8 + rnd(i, 2, 2) * 0.2)) * (0.7 + 0.5 * rnd(i, 0, 2)); if h > 2. { flame(p, to.0 - 25. + i as f32 * 10., ground + 2. - (i % 2) as f32 * 3., h, e, i); } }
                for i in 0..12 { let k = (e * 1.3 + rnd(i, 3, 2)).fract(); let r = 3. * (1. - k) * (1. - part(e, 0.75, 1.)); if r > 0.5 { p.blob(to.0 - 30. + rnd(i, 4, 2) * 60. + (k * 7. + i as f32).sin() * 5., ground - k * 92., r, r, if i % 2 == 0 { 0xffd23f } else { 0xff8a2e }); } }
            }
        }
        "ice" => {
            // spikes run along the ground and arrive one after another
            for i in 0..8 {
                let k = i as f32 / 7.; let s = k * 0.24;
                let up = ease(part(t, s, s + 0.09)); let gone = part(t, 0.7 + k * 0.06, 0.82 + k * 0.06);
                if up <= 0. || gone >= 1. { continue; }
                let (x, h) = (from.0 + 14. + (to.0 + 22. - from.0 - 14.) * k, (13. + k * k * 66.) * up * (1. - gone * 0.4)); let w = (6. + k * 9.) * (1. - gone); let lean = 6. + 7. * k;
                p.shape(&[(x - w, ground + 3.), (x - w * 0.6 + lean * 0.4, ground - h * 0.6), (x + lean, ground - h), (x + w * 0.8 + lean * 0.3, ground - h * 0.52), (x + w, ground + 3.)], false, 0x5fbdf0);
                p.shape(&[(x - w * 0.2, ground + 3.), (x + lean * 0.5, ground - h * 0.6), (x + lean, ground - h), (x + w * 0.8 + lean * 0.3, ground - h * 0.52), (x + w, ground + 3.)], false, 0x2f7fc9);
                p.shape(&[(x - w * 0.62, ground), (x - w * 0.3 + lean * 0.4, ground - h * 0.58), (x + lean * 0.8, ground - h * 0.86), (x - w * 0.2, ground)], false, 0xe4fbff);
            }
            if t > 0.24 { star(p, (to.0 + 4., to.1 - 6.), 38. * (1. - part(t, 0.24, 0.42)), 6, 0.3, 0.26, 0xffffff); }
            sparks(p, (to.0, to.1 + 6.), part(t, 0.7, 1.), 20, 74., 7., 44., 3, &[0xe4fbff, 0x9fdcff, 0x5fbdf0]);
            for i in 0..10 { let k = (t * 0.9 + rnd(i, 0, 7)).fract(); let r = 2.4 * bump(k) * bump(t); if r > 0.4 { star(p, (to.0 - 44. + rnd(i, 1, 7) * 90., ground - 84. + k * 70.), r * 2., 3, 0.3, k * 3., 0xe4fbff); } }
        }
        "lightning" => {
            let c = (to.0, ground);
            // it flickers: struck, dark, struck again somewhere slightly different
            let hit = [(0.06, 0.17), (0.23, 0.29), (0.36, 0.5)].iter().position(|s| t >= s.0 && t < s.1);
            let swell = ease(t * 8.) * (1. - part(t, 0.72, 0.95));
            for i in 0..6 { let r = (12. + rnd(i, 0, 4) * 9.) * swell; if r > 1. { p.blob(to.0 - 38. + i as f32 * 15., ground - 122. + rnd(i, 1, 4) * 8., r * 1.25, r, if hit.is_some() { 0xb9a8ff } else if i % 2 == 0 { 0x4a4470 } else { 0x5a5488 }); } }
            if let Some(n) = hit { p.glow(c.0, c.1 - 40., 76., 84., 0xb9a8ff, 0.4); bolt(p, (to.0 + n as f32 * 10. - 10., ground - 116.), c, 4.6 - n as f32 * 0.5, 11 + n as u32, 0x8a6aff); star(p, c, 24., 8, 0.4, n as f32, 0xffffff); }
            ring(p, c, 10. + 62. * ease(part(t, 0.06, 0.6)), 3. + 16. * ease(part(t, 0.06, 0.6)), if t > 0.06 { 6. * (1. - part(t, 0.06, 0.6)) } else { 0. }, 0xb9a8ff);
            for i in 0..6 { if rnd(i, (t * 24.) as i32, 5) > 0.45 && t > 0.1 && t < 0.92 { let (x, y) = (to.0 - 24. + rnd(i, 1, 5) * 48., ground - rnd(i, 2, 5) * 64.); let e = (x + (rnd(i, (t * 24.) as i32, 6) - 0.5) * 22., y + (rnd(i, (t * 24.) as i32, 7) - 0.5) * 22.); let m = ((x + e.0) / 2. + 5., (y + e.1) / 2. - 5.); line(p, (x, y), m, 2.2, 0xe0d8ff); line(p, m, e, 2.2, 0xe0d8ff); } }
            sparks(p, c, part(t, 0.36, 0.9), 12, 56., 4., 10., 6, &[0xffffff, 0xb9a8ff]);
        }
        "wind" => {
            let x = from.0 + 20. + (to.0 - from.0 - 20.) * ease(t * 1.8); let k = bump(0.12 + t * 0.88).powf(0.6);
            for i in 0..9 { let h = i as f32 / 8.; let (r, y) = ((7. + h * h * 34.) * k, ground - 3. - h * 96. * k); let sway = (t * 16. + h * 4.).sin() * 7. * h; let spin = t * 30. + i as f32 * 1.9; for (o, l, c) in [(0., 3.6, 0x6fc9b0), (2.4, 2.3, 0xd8fff0)] { let a = spin + o; crescent(p, (x + sway, y), r, 0.3, a, a + l, (3.4 + h * 4.) * k, c); } }
            for i in 0..12 { let a = t * 22. + i as f32 * 2.1; let h = (rnd(i, 0, 8) + t * 0.7).fract(); let r = (18. + h * 34.) * k; let (px, py) = (x + a.cos() * r, ground - 4. - h * 96. + a.sin() * r * 0.3); let s = 4. * k; if s > 0.8 { p.shape(&[(px - s, py), (px, py - s * 0.6), (px + s, py), (px, py + s * 0.6)], true, if i % 3 == 0 { 0xd8a24a } else { 0x5fae5a }); } }
            for s in [-1., 1.] { smoke(p, (x + s * 18., ground - 2.), (t * 2.).fract(), 7. * k, 5, 0xc9c0a8); }
        }
        "beam" => {
            let (grow, die) = (ease(part(t, 0.12, 0.2)), part(t, 0.78, 0.95));
            if t < 0.2 { let k = part(t, 0., 0.13); p.blob(from.0 + 6., from.1, 16. * k, 16. * k, 0x4fd8ff); p.blob(from.0 + 6., from.1, 10. * k, 10. * k, 0xffffff); }
            if grow > 0. && die < 1. {
                let end = from.0 + (to.0 + 74. - from.0) * grow; let w = (19. + (t * 95.).sin() * 2.4) * (1. - die);
                for (k, c) in [(1.35, 0x2f6fe8), (1., 0x4fd8ff), (0.58, 0xffffff)] { let v: Vec<P> = (0..=20).map(|i| { let q = i as f32 / 20.; (from.0 + 4. + (end - from.0) * q, from.1 - w * k * (0.55 + 0.45 * ease(q * 5.)) - (q * 17. - t * 70.).sin() * 2.) }).chain((0..=20).rev().map(|i| { let q = i as f32 / 20.; (from.0 + 4. + (end - from.0) * q, from.1 + w * k * (0.55 + 0.45 * ease(q * 5.)) + (q * 15. - t * 74.).sin() * 2.) })).collect(); if w * k > 0.6 { p.shape(&v, false, c); } }
                for i in 0..4 { let q = (t * 5. + i as f32 * 0.25).fract(); let x = from.0 + (end - from.0) * q; ring(p, (x, from.1), 5. * (1. - die), w * 1.75, 3. * (1. - q) * (1. - die), 0xb9f2ff); }
                star(p, (to.0 - 4., from.1), 34. * (1. - die) * (0.85 + rnd((t * 30.) as i32, 0, 3) * 0.3), 10, 0.52, t * 11., 0xffffff);
                sparks(p, (to.0, from.1), (t * 4.).fract(), 12, 70., 5., 12., (t * 4.) as u32 + 3, &[0xffffff, 0x4fd8ff]);
            }
            smoke(p, (to.0, to.1), part(t, 0.78, 1.), 17., 6, 0x8aa0c0);
        }
        "water" => {
            let c = (to.0, ground); let up = ease(part(t, 0., 0.2)); let down = part(t, 0.48, 0.85); let h = 104. * up * (1. - down * down);
            if h > 3. {
                for (k, col) in [(1., 0x1f6fc4), (0.76, 0x3fa9e8), (0.42, 0xbdf0ff)] { let w = 25. * k * (1. - down * 0.3); let v: Vec<P> = (0..=12).map(|i| { let q = i as f32 / 12.; (c.0 - w * (1.15 - q * 0.4 + 0.5 * (q - 0.5).powi(2)) + (q * 9. - t * 42.).sin() * 3., c.1 + 2. - h * k.sqrt() * q) }).chain((0..=12).rev().map(|i| { let q = i as f32 / 12.; (c.0 + w * (1.15 - q * 0.4 + 0.5 * (q - 0.5).powi(2)) + (q * 8. - t * 45.).sin() * 3., c.1 + 2. - h * k.sqrt() * q) })).collect(); p.shape(&v, false, col); }
                for i in 0..7 { let a = i as f32; let r = (9. + rnd(i, 0, 3) * 7.) * up * (1. - down); p.blob(c.0 - 27. + a * 9. + (t * 30. + a).sin() * 2., c.1 - h + (t * 26. + a * 2.).sin() * 4., r, r * 0.8, if i % 2 == 0 { 0xffffff } else { 0xbdf0ff }); }
            }
            ring(p, c, 24. + 62. * ease(t * 1.4), 7. + 17. * ease(t * 1.4), 7. * (1. - part(t, 0.1, 0.8)), 0xbdf0ff);
            for i in 0..16 { let q = part(t, 0.06 + rnd(i, 0, 5) * 0.2, 0.75 + rnd(i, 1, 5) * 0.2); let x = c.0 + (rnd(i, 2, 5) - 0.5) * 150. * q; let y = c.1 - 60. - (80. * q - 170. * q * q) * (0.7 + rnd(i, 3, 5) * 0.5) - 20. * (1. - q); let r = 4.6 * (1. - q) * f32::from(u8::from(q > 0.)); if r > 0.6 && y < c.1 { p.shape(&[(x - r, y), (x, y - r * 1.8), (x + r, y), (x, y + r)], true, if i % 3 == 0 { 0xffffff } else { 0x6fc9f5 }); } }
        }
        "poison" => {
            let q = part(t, 0., 0.26);
            if q < 1. { let c = along(q); let y = c.1 - 30. * (q * PI).sin(); for (r, c2) in [(10., 0x5a2f8f), (7.4, 0x9a5fd8), (3., 0xe6c8ff)] { p.blob(c.0 - (10. - r) * 0.3, y - (10. - r) * 0.3, r, r * 0.92, c2); } }
            else {
                let e = part(t, 0.26, 1.); let k = ease(e * 4.) * (1. - part(e, 0.72, 1.).powi(2));
                for i in 0..9 { let a = i as f32 * TAU / 9. + e * 1.1; let r = (15. + rnd(i, 0, 3) * 9.) * k; if r > 1. { p.blob(to.0 + a.cos() * 32. * k, to.1 + 8. + a.sin() * 21. * k, r, r * 0.86, if i % 2 == 0 { 0x6f3fa8 } else { 0x8a55c4 }); } }
                for i in 0..5 { let a = i as f32 * 1.7 - e * 2.; let r = 9. * k; if r > 1. { p.blob(to.0 + a.cos() * 18., to.1 + 6. + a.sin() * 12., r, r * 0.86, 0xb584e8); } }
                p.blob(to.0, ground + 1., 40. * k, 6. * k, 0x7fd04a);
                for i in 0..10 { let z = (e * 1.8 + rnd(i, 1, 9)).fract(); let r = (2.5 + rnd(i, 2, 9) * 3.6) * bump(z * 0.92 + 0.08) * k; if r > 0.8 { let (x, y) = (to.0 - 34. + rnd(i, 3, 9) * 68., ground - z * 82.); p.blob(x, y, r, r, 0x7fd04a); p.blob(x - r * 0.3, y - r * 0.3, r * 0.36, r * 0.36, 0xe8ffc8); } }
                // it says what it does: a small skull over the victim
                let s = bump(part(e, 0.18, 0.9)).powf(0.4); if s > 0.2 { let y = to.1 - 48. - 8. * e; p.blob(to.0, y, 10. * s, 9. * s, 0xf3ffe6); p.rect(to.0 - 5. * s, y + 5. * s, 10. * s, 6. * s, 0xf3ffe6); for d in [-4., 4.] { p.blob(to.0 + d * s, y + 1., 2.6 * s, 3. * s, 0x3a1f5a); } }
            }
        }
        "gravity" => {
            let k = ease(part(t, 0., 0.22)) * (1. - part(t, 0.72, 0.8)); let c = (to.0, to.1 - 4.);
            for i in 0..22 { let z = (t * 2.2 + rnd(i, 0, 3)).fract(); let f = |z: f32| { let (a, r) = (rnd(i, 1, 3) * TAU + z * 5., 78. * (1. - z)); (c.0 + a.cos() * r, c.1 + a.sin() * r * 0.62) }; if t < 0.74 { line(p, f((z - 0.07).max(0.)), f(z), 3.4 * k * bump(z * 0.9 + 0.1), if i % 3 == 0 { 0xff7ad0 } else { 0x9a6aff }); } }
            for i in 0..5 { let a = -t * 16. + i as f32 * TAU / 5.; crescent(p, c, 40. * k, 0.62, a, a + 1.5, 9. * k, if i % 2 == 0 { 0x6a3fd0 } else { 0xc04ad8 }); }
            if k > 0.05 { p.blob(c.0, c.1, 27. * k, 25. * k, 0xffb0f0); p.blob(c.0, c.1, 24.5 * k, 22.5 * k, 0x0a0616); }
            let e = part(t, 0.78, 1.); if e > 0. { ring(p, c, 100. * ease(e), 62. * ease(e), 15. * (1. - e), 0xc79aff); star(p, c, 58. * (1. - e), 8, 0.2, 0.4, 0xffffff); sparks(p, c, e, 18, 100., 6., 0., 4, &[0xffffff, 0xff7ad0, 0x9a6aff]); }
        }
        "shield" => {
            // here `to` is the one who is protected; something flies in and is turned away
            let k = ease(part(t, 0., 0.16)); let k = k * (1. + 0.1 * bump(part(t, 0.1, 0.26))) * (1. - part(t, 0.86, 1.).powi(2)); let hit = part(t, 0.42, 0.7);
            let c = (to.0, to.1 + 4.); let jolt = if t > 0.42 { bump(hit) * 5. * (1. - hit) } else { 0. };
            let hex = |r: f32| -> Vec<P> { (0..28).map(|i| { let a = i as f32 * TAU / 28.; (c.0 - jolt + a.cos() * r, c.1 + a.sin() * r * 1.06) }).collect() };
            if k > 0.05 { p.glow(c.0, c.1, 60. * k, 62. * k, 0x4fd8ff, 0.42); let v = hex(56. * k); for i in 0..v.len() { line(p, v[i], v[(i + 1) % v.len()], 3.4, 0x9ff0ff); }
                for j in -3i32..=3 { for i in -3i32..=3 { let (x, y) = (i as f32 * 17. + (j & 1) as f32 * 8.5, j as f32 * 14.7); let d = (x * x + y * y).sqrt(); if d > 46. * k { continue; } let wave = (1. - ((d + x) * 0.5 + 46. - hit * 150.).abs() / 26.).max(0.) * f32::from(u8::from(t > 0.42)); let q = 7.6 * (0.35 + 0.6 * wave); for n in 0..6 { let f = |n: i32| { let a = n as f32 * TAU / 6. + PI / 6.; (c.0 - jolt + x + a.cos() * 8.6, c.1 + y + a.sin() * 8.6) }; line(p, f(n), f(n + 1), q * 0.3, if wave > 0.3 { 0xffffff } else { 0x5fc9f0 }); } } } }
            let s = (c.0 + 57., c.1 - 6.);
            if t < 0.42 { let q = part(t, 0.16, 0.42); if q > 0. { let x = s.0 + 96. * (1. - q); for i in (0..5).rev() { let r = 9. - i as f32 * 1.4; p.blob(x + i as f32 * 8., s.1, r, r * 0.8, [0xffffff, 0xffd23f, 0xff8a2e, 0xe2402a, 0x9a2430][i]); } } }
            else { star(p, s, 30. * (1. - hit), 8, 0.4, 0.3, 0xffffff); sparks(p, s, hit, 14, 66., 5., 22., 5, &[0xffd23f, 0xffffff, 0xff8a2e]); }
        }
        _ => {
            // heal: light climbs from the feet, plus signs rise, a ring closes at the end
            let k = ease(t * 5.) * (1. - part(t, 0.78, 1.));
            for i in 0..7 { let x = to.0 - 33. + i as f32 * 11.; let h = (46. + rnd(i, 0, 4) * 56.) * k * (0.7 + 0.3 * (t * 14. + i as f32 * 1.4).sin()); let w = 3.6 * k; if h > 2. && w > 0.4 { p.shape(&[(x - w, ground + 2.), (x - w * 0.3, ground - h), (x + w * 0.3, ground - h), (x + w, ground + 2.)], false, mix(0x3fc97a, 0xe8ffd0, rnd(i, 1, 4))); } }
            for i in 0..3 { let z = (t * 1.6 + i as f32 / 3.).fract(); ring(p, (to.0, ground - z * 76.), 40. - z * 8., 11. - z * 2., 4.6 * bump(z) * k, 0xc8ffb0); }
            for i in 0..9 { let z = (t * 1.25 + rnd(i, 2, 4)).fract(); let s = (4. + rnd(i, 3, 4) * 4.) * bump(z).powf(0.5) * k; let (x, y) = (to.0 - 38. + i as f32 * 9.5 + (z * 6.).sin() * 3., ground - 8. - z * 96.); if s > 0.9 { for (g, c) in [(1.4, 0x1f8a5a), (0., 0xf0ffe0)] { p.rect(x - s - g, y - s * 0.34 - g, s * 2. + g * 2., s * 0.68 + g * 2., c); p.rect(x - s * 0.34 - g, y - s - g, s * 0.68 + g * 2., s * 2. + g * 2., c); } p.rect(x - s, y - s * 0.34, s * 2., s * 0.68, 0xf0ffe0); } }
        }
    }
}
