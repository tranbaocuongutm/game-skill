//! One flat drawing, many looks. Give it a picture with flat colours (no outline); each look reads three things
//! from it: the colour, how far the next border is, and how bright it is. See references/styles.md.
use crate::pen::{shade, Pen};
use tiny_skia::Pixmap;

type C = [f32; 3];

pub const ALL: [&str; 18] = ["ink", "poster", "pixel", "handheld", "onebit", "paper", "watercolour", "woodblock", "wash", "comic", "glass", "lowpoly", "stitch", "bricks", "neon", "blueprint", "chalk", "oil"];

fn rgb(h: u32) -> C { [(h >> 16 & 255) as f32, (h >> 8 & 255) as f32, (h & 255) as f32] }
fn hex(c: C) -> u32 { c.iter().fold(0, |o, v| o << 8 | v.clamp(0., 255.).round() as u32) }
fn mix(a: C, b: C, k: f32) -> C { let k = k.clamp(0., 1.); [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k] }
fn mul(a: C, k: f32) -> C { a.map(|v| v * k) }
fn lum(c: C) -> f32 { (c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722) / 255. }
fn far(a: C, b: C) -> f32 { (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt() }
/// 1 below `e`, 0 above, soft over `w`.
fn under(v: f32, e: f32, w: f32) -> f32 { ((e - v) / w + 0.5).clamp(0., 1.) }
/// Push a colour away from grey.
fn vivid(c: C, k: f32) -> C { let g = lum(c) * 255.; c.map(|v| (g + (v - g) * k).clamp(0., 255.)) }

fn rnd(x: i32, y: i32, s: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77) ^ s.wrapping_mul(0xc2b2_ae3d);
    h = (h ^ h >> 15).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ h >> 12).wrapping_mul(0x297a_2d39);
    (h ^ h >> 15) as f32 / u32::MAX as f32
}
fn noise(x: f32, y: f32, s: u32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let f = |v: f32| v * v * (3. - 2. * v);
    let (fx, fy) = (f(x - ix), f(y - iy));
    let r = |a, b| rnd(ix as i32 + a, iy as i32 + b, s);
    let (t, b) = (r(0, 0) + (r(1, 0) - r(0, 0)) * fx, r(0, 1) + (r(1, 1) - r(0, 1)) * fx);
    t + (b - t) * fy
}
fn cloud(x: f32, y: f32, s: u32) -> f32 { noise(x, y, s) * 0.55 + noise(x * 2.1, y * 2.1, s + 1) * 0.3 + noise(x * 4.3, y * 4.3, s + 2) * 0.15 }
/// Ordered dither threshold, 0..1.
fn bayer(x: i32, y: i32) -> f32 {
    const B: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    (B[((y & 3) * 4 + (x & 3)) as usize] as f32 + 0.5) / 16.
}

struct Src { w: i32, h: i32, u: f32, id: Vec<u16>, pal: Vec<C>, area: Vec<usize>, hard: Vec<f32>, any: Vec<f32> }

impl Src {
    fn new(p: &Pixmap, u: f32) -> Src {
        let (w, h) = (p.width() as i32, p.height() as i32);
        let n = (w * h) as usize;
        let px: Vec<u32> = p.pixels().iter().map(|c| (c.red() as u32) << 16 | (c.green() as u32) << 8 | c.blue() as u32).collect();
        let mut count = std::collections::BTreeMap::new();
        // a real colour fills some area; the in-between colours of a smoothed border never do
        for y in 1..h - 1 { for x in 1..w - 1 {
            let i = (y * w + x) as usize;
            let c = px[i];
            if (-1..=1).all(|b: i32| (-1..=1).all(|a: i32| px[(i as i32 + b * w + a) as usize] == c)) { *count.entry(c).or_insert(0usize) += 1; }
        } }
        let mut top: Vec<(u32, usize)> = count.into_iter().collect();
        top.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        top.truncate(255);
        let find: std::collections::HashMap<u32, u16> = top.iter().enumerate().map(|(i, c)| (c.0, i as u16)).collect();
        let mut id: Vec<u16> = px.iter().map(|c| *find.get(c).unwrap_or(&u16::MAX)).collect();
        // smoothed border pixels belong to whichever region is next to them
        while id.contains(&u16::MAX) {
            let old = id.clone();
            let mut grew = false;
            for i in 0..n {
                if old[i] != u16::MAX { continue; }
                let x = i as i32 % w;
                let near = [(x > 0, -1), (x < w - 1, 1), (i as i32 >= w, -w), ((i as i32) < w * (h - 1), w)];
                let mut best = (f32::MAX, u16::MAX);
                for (ok, d) in near { if ok { let j = old[(i as i32 + d) as usize]; if j != u16::MAX { let e = far(rgb(px[i]), rgb(top[j as usize].0)); if e < best.0 { best = (e, j); } } } }
                if best.1 != u16::MAX { id[i] = best.1; grew = true; }
            }
            if !grew { id.iter_mut().filter(|v| **v == u16::MAX).for_each(|v| *v = 0); }
        }
        let pal: Vec<C> = if top.is_empty() { vec![rgb(px[0])] } else { top.iter().map(|c| rgb(c.0)).collect() };
        let mut area = vec![0; pal.len()];
        id.iter().for_each(|i| area[*i as usize] += 1);
        let mut s = Src { w, h, u, id, pal, area, hard: vec![], any: vec![] };
        s.any = s.border(1.);
        s.hard = s.border(78.);
        s
    }
    /// Distance in art units to the nearest border whose two colours differ by more than `min`.
    fn border(&self, min: f32) -> Vec<f32> {
        let (w, h) = (self.w, self.h);
        let mut d = vec![1e6f32; (w * h) as usize];
        for y in 0..h { for x in 0..w {
            let i = (y * w + x) as usize;
            for (ok, j) in [(x + 1 < w, i + 1), (y + 1 < h, i + w as usize)] {
                if ok && self.id[i] != self.id[j] && far(self.pal[self.id[i] as usize], self.pal[self.id[j] as usize]) > min { d[i] = 0.; d[j] = 0.; }
            }
        } }
        let r = std::f32::consts::SQRT_2;
        let mut pass = |x: i32, y: i32, s: i32| {
            let i = (y * w + x) as usize;
            for (dx, dy, c) in [(-s, 0, 1.), (0, -s, 1.), (-s, -s, r), (s, -s, r)] {
                let (a, b) = (x + dx, y + dy);
                if a >= 0 && b >= 0 && a < w && b < h { d[i] = d[i].min(d[(b * w + a) as usize] + c); }
            }
        };
        for y in 0..h { for x in 0..w { pass(x, y, 1); } }
        for y in (0..h).rev() { for x in (0..w).rev() { pass(x, y, -1); } }
        d.iter_mut().for_each(|v| *v /= self.u);
        d
    }
    // positions below are in art units
    fn i(&self, x: f32, y: f32) -> usize { ((y * self.u) as i32).clamp(0, self.h - 1) as usize * self.w as usize + ((x * self.u) as i32).clamp(0, self.w - 1) as usize }
    fn c(&self, x: f32, y: f32) -> C { self.pal[self.id[self.i(x, y)] as usize] }
    /// Smaller regions are taken to lie on top of larger ones.
    fn over(&self, x: f32, y: f32, i: usize) -> bool { let j = self.i(x, y); self.id[j] != self.id[i] && self.area[self.id[j] as usize] < self.area[self.id[i] as usize] }
    fn each(&self, f: impl Fn(f32, f32, usize) -> C) -> Pixmap {
        let mut o = Pixmap::new(self.w as u32, self.h as u32).unwrap();
        for (i, p) in o.data_mut().chunks_exact_mut(4).enumerate() {
            let c = f((i as i32 % self.w) as f32 / self.u + 0.01, (i as i32 / self.w) as f32 / self.u + 0.01, i);
            for k in 0..3 { p[k] = c[k].clamp(0., 255.).round() as u8; }
            p[3] = 255;
        }
        o
    }
}

/// `u` is how many pixels one art unit has, so a look keeps its proportions at every size.
pub fn apply(look: &str, flat: &Pixmap, u: f32) -> Option<Pixmap> {
    let s = Src::new(flat, u);
    let aa = 1. / u;
    let grain = |x: f32, y: f32| rnd((x * u) as i32, (y * u) as i32, 9) - 0.5;
    Some(match look {
        "ink" => s.each(|x, y, i| mix(s.c(x, y), rgb(0x2b2333), under(s.hard[i], 0.9 + 0.5 * noise(x / 9., y / 9., 1), aa))),
        "poster" => {
            // few inks, and shade made only of grain that gathers at one side of each form
            const INK: [u32; 8] = [0xfff1d6, 0xffc857, 0xf4845f, 0xc8402f, 0x7fc8b4, 0x2f8f8b, 0x1d4e63, 0x22223b];
            let snap: Vec<C> = s.pal.iter().map(|c| *INK.map(rgb).iter().min_by(|a, b| far(**a, *c).total_cmp(&far(**b, *c))).unwrap()).collect();
            s.each(|x, y, i| {
                let c = snap[s.id[i] as usize];
                let gather = (-s.any[i] / 16.).exp() * 0.75 * noise(x / 40. + 3., y / 40., 4).powf(0.6);
                if rnd((x * u) as i32, (y * u) as i32, 5) < gather { rgb(shade(hex(c), if lum(c) < 0.25 { 0.22 } else { -0.3 })) } else { c }
            })
        }
        "pixel" => s.each(|x, y, _| {
            const P: f32 = 3.;
            let (cx, cy) = ((x / P) as i32, (y / P) as i32);
            let at = |a: i32, b: i32| s.c((cx + a) as f32 * P + P / 2., (cy + b) as f32 * P + P / 2.);
            let c = at(0, 0);
            // the darker side of a border carries the line, one pixel wide
            if [(1, 0), (0, 1), (-1, 0), (0, -1)].iter().any(|d| { let n = at(d.0, d.1); far(n, c) > 78. && lum(n) > lum(c) }) { return rgb(shade(hex(c), -0.55)); }
            let light = 0.62 - y * u / s.h as f32 * 0.6 + (bayer(cx, cy) - 0.5) * 0.35;
            if light > 0.5 { rgb(shade(hex(c), 0.18)) } else if light < 0.12 { rgb(shade(hex(c), -0.16)) } else { c }
        }),
        "handheld" => s.each(|x, y, _| {
            const P: f32 = 2.6;
            let (cx, cy) = ((x / P) as i32, (y / P) as i32);
            let i = s.i(cx as f32 * P + P / 2., cy as f32 * P + P / 2.);
            let mut v = lum(s.pal[s.id[i] as usize]);
            if s.hard[i] < P * 0.45 { v *= 0.35; }
            let step = (v * 1.25 * 3. + bayer(cx, cy) - 0.75).round().clamp(0., 3.) as usize;
            // the thin gap between the dots of the screen
            let gap = x / P - cx as f32 > 0.86 || y / P - cy as f32 > 0.86;
            mix(rgb([0x1c3a2a, 0x3f6b3c, 0x8aa83a, 0xc9d66b][step]), rgb(0xc9d66b), if gap { 0.22 } else { 0. })
        }),
        "onebit" => s.each(|x, y, _| {
            const P: f32 = 1.6;
            let (cx, cy) = ((x / P) as i32, (y / P) as i32);
            let i = s.i(cx as f32 * P + P / 2., cy as f32 * P + P / 2.);
            let v = (lum(s.pal[s.id[i] as usize]) - 0.2) * 1.6;
            rgb(if s.hard[i] < P * 0.5 || v < bayer(cx, cy) { 0x2a2438 } else { 0xf5ecd8 })
        }),
        "paper" => s.each(|x, y, i| {
            let mut c = mix(s.c(x, y), rgb(0xfff4e0), 0.08);
            // what lies on top throws a soft shadow down and right; its own upper edge shows the thickness of the sheet
            let shadow = (1..=9).filter(|k| { let k = *k as f32 * 0.75; s.over(x - k * 0.7, y - k, i) }).count() as f32 / 9.;
            c = mix(c, rgb(0x2a2140), shadow * 0.55);
            let j = s.i(x - 0.8, y - 1.1);
            if s.id[j] != s.id[i] && s.area[s.id[i] as usize] < s.area[s.id[j] as usize] { c = mix(c, [255.; 3], 0.55); }
            let fibre = noise(x * 1.7, y * 0.5, 3) - 0.5 + (noise(x * 0.4, y * 1.9, 4) - 0.5);
            mul(c, 1. + fibre * 0.1 + grain(x, y) * 0.05)
        }),
        "watercolour" => s.each(|x, y, _| {
            let (a, b) = (x + (cloud(x / 11., y / 11., 2) - 0.5) * 9., y + (cloud(x / 11., y / 11., 7) - 0.5) * 9.);
            let i = s.i(a, b);
            let paper = rgb(0xfbf6ea);
            let c = vivid(s.c(a, b), 1.25);
            // pigment floats to the rim and dries there; inside it pools and thins
            let pool = cloud(x / 34., y / 34., 5);
            let rim = (-s.any[i] / 1.6).exp();
            let k = 0.34 + pool * 0.72 + rim * 0.3;
            let c = mix(paper, c, k);
            let c = mix(c, mul(c, 0.62), rim * 0.55);
            let c = mix(c, paper, under(s.any[i], 0.35, aa) * 0.6 * noise(x / 14., y / 14., 8));
            mul(c, 1. - (noise(x * 1.3, y * 1.3, 6) - 0.4).max(0.) * 0.12 + grain(x, y) * 0.03)
        }),
        "woodblock" => {
            // a few earth colours, each from its own block that never lands quite right, then the dark line block
            const INK: [u32; 7] = [0xf1e3c3, 0xe2a83a, 0xc7472e, 0x6f9a66, 0x3e6b74, 0x9fb7a4, 0x4a2f27];
            let snap: Vec<C> = s.pal.iter().map(|c| *INK.map(rgb).iter().min_by(|a, b| far(**a, *c).total_cmp(&far(**b, *c))).unwrap()).collect();
            s.each(|x, y, i| {
                let paper = mix(rgb(0xf1e3c3), rgb(0xd9c08d), noise(x / 3., y * 1.4, 2) * 0.35);
                let c = snap[s.id[s.i(x - 1.7, y + 1.3)] as usize];
                let wear = noise(x / 1.8, y / 1.8, 3) * 0.6 + noise(x / 0.9, y / 14., 4) * 0.4;
                let c = mix(paper, c, if wear > 0.74 { 0.25 } else { 0.93 });
                let line = under(s.hard[i], 1.2 + noise(x / 6., y / 6., 5) * 1.1, aa);
                mix(c, rgb(0x2a211f), if noise(x / 1.2, y / 1.2, 6) > 0.86 { line * 0.3 } else { line })
            })
        }
        "wash" => s.each(|x, y, _| {
            let (a, b) = (x + (cloud(x / 13., y / 13., 2) - 0.5) * 11., y + (cloud(x / 13., y / 13., 7) - 0.5) * 11.);
            let i = s.i(a, b);
            let c = s.c(a, b);
            let paper = mix(rgb(0xf3ecdc), rgb(0xe2d6bd), cloud(x / 60., y / 60., 1) * 0.6);
            let red = c[0] > 185. && c[1] < 115.; // one accent survives
            let ink = if red { rgb(0xc23b22) } else { rgb(0x25262c) };
            let dark = ((1. - lum(c)) * 1.25).powf(1.6);
            let brush = noise(x / 22., y / 1.6, 3);
            let k = dark * (0.75 + 0.6 * cloud(x / 26., y / 26., 5)) + (-s.hard[i] / 1.3).exp() * 0.5 * brush;
            mul(mix(paper, ink, if red { 0.72 + 0.2 * brush } else { k.min(0.94) }), 1. + grain(x, y) * 0.04)
        }),
        "comic" => s.each(|x, y, i| {
            const D: f32 = 5.2;
            let c = vivid(s.c(x, y), 1.35);
            let (a, b) = ((x + y) * 0.7071 / D, (x - y) * 0.7071 / D);
            let r = ((a - a.floor() - 0.5).powi(2) + (b - b.floor() - 0.5).powi(2)).sqrt() * D;
            // darkness is the size of the dots
            let size = ((1. - lum(c)) * 0.75 + y * u / s.h as f32 * 0.3).sqrt() * D * 0.46;
            let c = mix(mix(c, [255.; 3], 0.24), mul(c, 0.78), under(r, size, aa));
            mix(c, rgb(0x15131c), under(s.hard[i], 1.5, aa))
        }),
        "glass" => s.each(|x, y, i| {
            const G: f32 = 27.;
            let (cx, cy) = ((x / G).floor() as i32, (y / G).floor() as i32);
            let (mut a, mut b, mut id) = ((1e9f32, 0., 0.), 1e9f32, 0.);
            for j in -1..=1 { for k in -1..=1 {
                let (px, py) = ((cx + k) as f32 * G + rnd(cx + k, cy + j, 1) * G, (cy + j) as f32 * G + rnd(cx + k, cy + j, 2) * G);
                let d = ((px - x).powi(2) + (py - y).powi(2)).sqrt();
                if d < a.0 { b = a.0; a = (d, px, py); id = rnd(cx + k, cy + j, 3); } else if d < b { b = d; }
            } }
            let c = vivid(s.c(x, y), 1.3);
            let glow = 1.12 - a.0 / G * 0.4;
            let c = mul(c, glow * (0.82 + id * 0.36) + (noise(x / 5., y / 1.7, 4) - 0.5) * 0.12);
            let lead = under(s.hard[i], 1.5, aa).max(under((b - a.0) / 2., 0.8, aa));
            let shine = under((s.hard[i]).min((b - a.0) / 2.), 0.35, aa);
            mix(mix(c, rgb(0x17141f), lead), rgb(0x565066), shine * 0.7)
        }),
        "lowpoly" => {
            const G: f32 = 7.;
            let (w, h) = (s.w as f32 / u, s.h as f32 / u);
            let mut p = Pen::new("poly", w, h, u);
            // the flat drawing lies underneath: thin triangles may still leave a pixel open
            p.pm = s.each(|x, y, _| s.c(x, y));
            (p.rough, p.line, p.shadow) = (0., 0., false);
            let at = |i: i32, j: i32| (i as f32 * G + (rnd(i, j, 1) - 0.5) * G * 0.8, j as f32 * G + (rnd(i, j, 2) - 0.5) * G * 0.8);
            for j in -1..(h / G) as i32 + 2 { for i in -1..(w / G) as i32 + 2 {
                let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
                for (n, t) in [[a, b, c], [b, d, c]].into_iter().enumerate() {
                    let m = ((t[0].0 + t[1].0 + t[2].0) / 3., (t[0].1 + t[1].1 + t[2].1) / 3.);
                    let k = (rnd(i * 2 + n as i32, j, 3) - 0.5) * 0.34;
                    // grown a little, so no gap shows between two neighbours
                    let t = t.map(|q| (q.0 + (q.0 - m.0) * 0.07, q.1 + (q.1 - m.1) * 0.07));
                    p.shape(&t, false, shade(hex(s.c(m.0.clamp(0., w - 1.), m.1.clamp(0., h - 1.))), k));
                }
            } }
            p.pm
        }
        "stitch" => s.each(|x, y, _| {
            const P: f32 = 4.;
            let (cx, cy) = ((x / P) as i32, (y / P) as i32);
            let (fx, fy) = (x / P - cx as f32 - 0.5, y / P - cy as f32 - 0.5);
            let c = mul(s.c(cx as f32 * P + P / 2., cy as f32 * P + P / 2.), 1.04 + rnd(cx, cy, 1) * 0.16);
            let cloth = mix(rgb(0xe9dfca), rgb(0xb9ab90), if fx.abs() > 0.4 && fy.abs() > 0.4 { 0.8 } else { 0.15 });
            let (up, down) = ((fx + fy).abs() * 0.7071, (fx - fy).abs() * 0.7071);
            let end = fx.abs().max(fy.abs()) < 0.49;
            // the second thread crosses over the first
            if end && up < 0.25 { mul(c, 1.14 - up * 1.2 + 0.1 * ((fx - fy) * 19.).sin()) } else if end && down < 0.25 { mul(c, 0.94 - down * 1.2 + 0.08 * ((fx + fy) * 19.).sin()) } else { mix(cloth, mul(c, 0.8), 0.6) }
        }),
        "bricks" => s.each(|x, y, _| {
            const P: f32 = 8.;
            let (cx, cy) = ((x / P) as i32, (y / P) as i32);
            let (fx, fy) = (x / P - cx as f32 - 0.5, y / P - cy as f32 - 0.5);
            let c = vivid(s.c(cx as f32 * P + P / 2., cy as f32 * P + P / 2.), 1.15);
            let r = (fx * fx + fy * fy).sqrt();
            let shade_at = ((fx - 0.09).powi(2) + (fy - 0.12).powi(2)).sqrt();
            let e = aa / P;
            let mut k = 1.;
            if fx < -0.46 || fy < -0.46 { k = 1.14 } else if fx > 0.45 || fy > 0.45 { k = 0.7 }
            let mut o = mul(c, k * (1. - 0.32 * under(shade_at, 0.33, 0.08)));
            o = mix(o, mul(c, 1.04), under(r, 0.31, e));
            let ring = under((r - 0.29).abs(), 0.025, e);
            mix(o, if fx + fy < 0. { mix(c, [255.; 3], 0.6) } else { mul(c, 0.72) }, ring)
        }),
        "neon" => s.each(|x, y, i| {
            let c = vivid(mix(s.c(x, y), [255.; 3], 0.12), 2.6);
            let d = s.hard[i];
            let dark = mix(rgb(0x0b0a1d), mul(c, 0.2), 0.55);
            let c = mul(c, 1.15);
            let glow = (-d / 5.).exp() * 0.75 + (-d / 18.).exp() * 0.22;
            let o = [dark[0] + c[0] * glow, dark[1] + c[1] * glow, dark[2] + c[2] * glow];
            mul(mix(o, mix(c, [255.; 3], 0.75), under(d, 0.8, aa)), if (y * 0.5).fract() < 0.5 { 1. } else { 0.9 })
        }),
        "blueprint" => s.each(|x, y, i| {
            let base = mix(rgb(0x1d4f91), rgb(0x163d74), cloud(x / 70., y / 70., 1));
            let g = |v: f32, e: f32| { let m = v % e; m.min(e - m) };
            let mut k = under(g(x, 10.).min(g(y, 10.)), 0.18, aa) * 0.13;
            k = k.max(under(g(x, 50.).min(g(y, 50.)), 0.3, aa) * 0.24);
            // darkness is told by hatching
            let v = lum(s.c(x, y));
            if v < 0.55 { k = k.max(under(g(x + y, if v < 0.3 { 4. } else { 7. }), 0.3, aa) * 0.42); }
            k = k.max(under(s.any[i], 0.25, aa) * 0.4).max(under(s.hard[i], 0.65, aa) * 0.95);
            mix(base, rgb(0xeaf4ff), k)
        }),
        "chalk" => s.each(|x, y, _| {
            let (a, b) = (x + (noise(x / 5., y / 5., 2) - 0.5) * 2.4, y + (noise(x / 5., y / 5., 7) - 0.5) * 2.4);
            let i = s.i(a, b);
            let board = mix(rgb(0x2c3d38), rgb(0x45564f), cloud(x / 45., y / 22., 1) * 0.8);
            let tooth = noise(x * 1.25, y * 1.25, 3) * 0.6 + rnd((x * 1.6) as i32, (y * 1.6) as i32, 4) * 0.4;
            let c = mix(vivid(s.c(a, b), 1.3), [255.; 3], 0.3);
            // the side of the chalk, dragged one way, catches only the high spots
            let drag = 0.5 + 0.5 * ((x * 0.8 + y * 1.1) / 2.2 + noise(x / 12., y / 12., 5) * 4.).sin();
            let fill = if tooth < 0.44 + drag * 0.14 { 0.74 } else { 0.16 };
            let o = mix(board, c, fill);
            mix(o, rgb(0xfbf8ee), if tooth < 0.74 { under(s.hard[i], 1.25, aa) } else { 0. })
        }),
        "oil" => {
            let (w, h) = (s.w as f32 / u, s.h as f32 / u);
            let mut p = Pen::new("oil", w, h, u);
            (p.rough, p.line, p.shadow) = (0., 0., false);
            p.rect(-4., -4., w + 8., h + 8., 0x6b4a3a);
            // large strokes first, then smaller ones that keep to the forms
            for (n, (len, wide)) in [(34., 13.), (17., 6.5), (8.5, 3.2), (4.6, 1.8)].into_iter().enumerate() {
                let step = wide * 0.72;
                let mut spots: Vec<(f32, i32, i32)> = vec![];
                for j in 0..(h / step) as i32 + 2 { for i in 0..(w / step) as i32 + 2 { spots.push((rnd(i, j, 10 + n as u32), i, j)); } }
                spots.sort_by(|a, b| a.0.total_cmp(&b.0));
                for (_, i, j) in spots {
                    let r = |k| rnd(i, j, 20 + n as u32 * 8 + k);
                    let (x, y) = (((i as f32 + r(0)) * step).min(w - 0.5), ((j as f32 + r(1)) * step).min(h - 0.5));
                    let d = s.any[s.i(x, y)];
                    if d < wide * 0.42 && n < 3 || n > 0 && d > len * 1.3 && r(2) > 0.12 { continue; }
                    // run along the nearest border: the direction in which the distance does not change
                    let g = |a: f32, b: f32| s.any[s.i((x + a).clamp(0., w - 0.5), (y + b).clamp(0., h - 0.5))];
                    let (gx, gy) = (g(2., 0.) - g(-2., 0.), g(0., 2.) - g(0., -2.));
                    let ang = if gx.abs() + gy.abs() > 0.3 && d < 26. { gx.atan2(-gy) } else { (noise(x / 60., y / 60., 3) - 0.5) * 1.6 };
                    let (dx, dy) = (ang.cos() * len * 0.5, ang.sin() * len * 0.5);
                    let c = shade(hex(vivid(s.c(x, y), 1.15)), (r(3) - 0.5) * 0.3);
                    p.limb(&[(x - dx, y - dy), (x + dy * 0.12, y - dx * 0.12), (x + dx, y + dy)], wide + 1., c);
                    // a ridge of thick paint catches the light
                    if n > 0 { p.limb(&[(x - dx * 0.8 - dy.signum() * 0., y - dy * 0.8 - wide * 0.28), (x + dx * 0.8, y + dy * 0.8 - wide * 0.28)], wide * 0.16 + 1., shade(c, 0.2)); }
                }
            }
            p.pm
        }
        _ => return None,
    })
}

