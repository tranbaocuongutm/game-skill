//! A place in layers, far to near, under one light. See references/scenes.md.
use crate::{pen::Pen, rig::{self, Act, LOOK}};
use std::f32::consts::TAU;

type P = (f32, f32);
pub const NIGHT: u32 = 0x2b2333;

/// Blend two colours.
pub fn mix(a: u32, b: u32, k: f32) -> u32 {
    (0..3).fold(0, |o, i| { let c = |v: u32| (v >> (16 - 8 * i) & 255) as f32; o << 8 | (c(a) + (c(b) - c(a)) * k.clamp(0., 1.)).round() as u32 })
}
/// Near things: line and shaded side.
pub fn ink(p: &mut Pen, line: f32) { (p.line, p.shadow, p.rough) = (line, line > 0., 0.25); }
/// Far things and light: flat, no line.
pub fn plain(p: &mut Pen) { (p.line, p.shadow, p.rough) = (0., false, 0.); }

/// One light setup for a whole scene. Every layer is mixed toward `air` by its distance.
#[derive(Clone, Copy)]
pub struct Light { pub top: u32, pub low: u32, pub air: u32, pub tint: u32, pub k: f32, pub sun: Option<(P, u32)>, pub lamps: bool, pub stars: bool }
pub const DAY: Light = Light { top: 0x6db3dc, low: 0xdff1ea, air: 0xc4e2ea, tint: 0xfff6d8, k: 0.06, sun: Some(((0.74, 0.2), 0xfffbe6)), lamps: false, stars: false };
pub const DUSK: Light = Light { top: 0x5a5a9c, low: 0xffc58a, air: 0xf3a684, tint: 0xb0507a, k: 0.24, sun: Some(((0.62, 0.5), 0xfff0c0)), lamps: true, stars: false };
pub const DARK: Light = Light { top: 0x141a3c, low: 0x3d5488, air: 0x35497c, tint: 0x101a48, k: 0.6, sun: Some(((0.78, 0.18), 0xf2f0dc)), lamps: true, stars: true };

/// Width, height, camera position, time 0..1 and light. `draw` is the sample place; the other methods are for yours.
pub struct View { pub w: f32, pub h: f32, pub cam: f32, pub t: f32, pub l: Light }
impl View {
    pub fn c(&self, rgb: u32, far: f32) -> u32 { mix(mix(rgb, self.l.tint, self.l.k), self.l.air, far) }
    /// Screen x of a thing that repeats every `every` units on a layer that moves at `speed` of the camera.
    pub fn repeat(&self, every: f32, off: f32, speed: f32) -> Vec<(f32, i32)> {
        let start = ((self.cam * speed - off) / every).floor() as i32 - 1;
        (start..start + (self.w / every) as i32 + 4).map(|i| (i as f32 * every + off - self.cam * speed, i)).collect()
    }
    pub fn ridge(&self, p: &mut Pen, base: f32, tall: f32, speed: f32, rgb: u32, sharp: bool) {
        let mut pts = vec![(-30., self.h + 30.)];
        let step = if sharp { 34. } else { 16. };
        let x0 = (self.cam * speed / step).floor() as i32 - 2;
        for i in x0..x0 + (self.w / step) as i32 + 6 {
            let u = i as f32;
            let y = if sharp { (u * 0.83).sin() * 0.5 + (u * 0.37 + 1.).sin() * 0.35 + (u * 2.4).sin() * 0.28 } else { (u * 0.13).sin() * 0.6 + (u * 0.057 + 2.).sin() * 0.4 };
            pts.push((u * step - self.cam * speed, base - tall * (0.5 + 0.5 * y)));
        }
        pts.push((self.w + 60., self.h + 30.));
        p.shape(&pts, false, rgb);
    }
    pub fn pine(&self, p: &mut Pen, x: f32, y: f32, k: f32, far: f32, seed: i32) {
        let g = self.c([0x3f8060, 0x4f9d69, 0x35705c][seed.rem_euclid(3) as usize], far);
        let s = (self.t * TAU + seed as f32).sin() * 1.6 * k;
        p.rect(x - 3. * k, y - 14. * k, 6. * k, 15. * k, self.c(0x6b4636, far));
        for i in 0..3 { let (w, b, h) = (24. - 5.5 * i as f32, 10. + 19. * i as f32, 32.); let m = (i + 1) as f32 / 3. * s; p.shape(&[(x - w * k + m * 0.6, y - b * k), (x + m, y - (b + h) * k), (x + w * k + m * 0.6, y - b * k), (x + m * 0.6, y - (b - 4.) * k)], false, g); }
    }
    pub fn house(&self, p: &mut Pen, x: f32, y: f32, far: f32, i: i32) {
        let c = |v| self.c(v, far);
        let wall = c([0xf3dfb8, 0xe8b99a, 0xcfdcd2][i.rem_euclid(3) as usize]);
        p.shape(&[(x - 34., y), (x - 34., y - 46.), (x + 34., y - 46.), (x + 34., y)], false, wall);
        p.shape(&[(x - 42., y - 43.), (x - 24., y - 74.), (x + 24., y - 74.), (x + 42., y - 43.)], false, c([0xc8553d, 0x7a5a86, 0x3f7f86][i.rem_euclid(3) as usize]));
        p.rect(x - 9., y - 28., 16., 28., c(0x6b4636));
        let lamp = if self.l.lamps { 0xffd877 } else { c(0x7fb0c4) };
        for dx in [-24., 14.] { p.rect(x + dx, y - 34., 12., 12., lamp); }
        if self.l.lamps { let line = p.line; plain(p); for dx in [-18., 20.] { p.glow(x + dx, y - 28., 30., 26., 0xffc45a, 0.55); } ink(p, line); }
    }
    /// The layers, far to near. `only` draws a single one, for the exploded picture.
    pub fn draw(&self, p: &mut Pen, only: Option<usize>, hero: bool) {
        let on = |i: usize| only.is_none_or(|o| o == i);
        let (w, h) = (self.w, self.h);
        let g = h * 0.8;
        plain(p);
        if on(0) {
            for i in 0..60 { let k = i as f32 / 59.; p.rect(-9., k * h * 0.75 - 2., w + 18., h, mix(self.l.top, self.l.low, k.powf(1.2))); }
            if self.l.stars { for i in 0..70 { let (x, y) = ((i as f32 * 97.3) % w, (i as f32 * i as f32 * 5.7) % (h * 0.5)); let a = 0.5 + 0.5 * ((self.t + i as f32 * 0.37) * TAU).sin(); p.glow(x, y, 1.7, 1.7, 0xffffff, 0.5 + a * 0.5); } }
            if let Some((q, c)) = self.l.sun { let (x, y) = (q.0 * w, q.1 * h); p.glow(x, y, h * 0.4, h * 0.36, c, 0.38); p.blob(x, y, h * 0.075, h * 0.075, c); }
            for (x, i) in self.repeat(310., 40., 0.06) { let y = h * (0.16 + 0.09 * (i.rem_euclid(3)) as f32); let c = mix(0xffffff, self.l.air, if self.l.stars { 0.85 } else { 0.25 }); for (dx, dy, r) in [(-32., 3., 15.), (0., -5., 23.), (31., 3., 16.)] { p.blob(x + dx, y + dy, r * 1.5, r * 0.66, c); } }
        }
        if on(1) { self.ridge(p, h * 0.62, h * 0.3, 0.12, self.c(0x6f7fa8, 0.62), true); }
        if on(2) { self.ridge(p, h * 0.7, h * 0.13, 0.25, self.c(0x5c8f8a, 0.42), false); for (x, i) in self.repeat(37., 0., 0.25) { self.pine(p, x + (i * 7 % 11) as f32, h * 0.71, 0.55 + 0.1 * (i.rem_euclid(3)) as f32, 0.42, i); } }
        if on(3) {
            self.ridge(p, h * 0.78, h * 0.05, 0.5, self.c(0x78ad62, 0.16), false);
            ink(p, 1.8);
            for (x, i) in self.repeat(300., 90., 0.5) { self.pine(p, x - 62., g - 4., 1.05, 0.12, i); self.house(p, x, g, 0.08, i); self.pine(p, x + 66., g - 2., 0.85, 0.12, i + 1); }
        }
        if on(4) {
            plain(p);
            p.rect(-9., g - 1., w + 18., h, self.c(0x8abf62, 0.));
            p.rect(-9., g + 12., w + 18., h * 0.1, self.c(0xe0c08a, 0.));
            p.rect(-9., g + 12. + h * 0.1, w + 18., h, self.c(0x6fa854, 0.));
            for (x, i) in self.repeat(23., 0., 1.) { let y = g + 16. + (i * 5).rem_euclid(9) as f32 * h * 0.009; p.blob(x, y, 4., 1.6, self.c(0xc9a570, 0.)); }
            ink(p, 1.8);
            for (x, i) in self.repeat(120., 30., 1.) {
                p.rect(x - 3., g - 21., 6., 25., self.c(0x9a6b48, 0.));
                p.rect(x, g - 16., 121., 5., self.c(0xb07f55, 0.));
                if i.rem_euclid(3) == 0 && self.l.lamps { p.rect(x - 2.5, g - 62., 5., 64., self.c(0x40384c, 0.)); p.blob(x, g - 64., 7., 8., 0xffd877); let li = p.line; plain(p); p.glow(x, g - 62., 62., 52., 0xffc45a, 0.5); p.glow(x, g + 18., 70., 13., 0xffc45a, 0.45); ink(p, li); }
            }
        }
        if hero && only.is_none() {
            let (x, y) = (w * 0.4, g + 12. + h * 0.075);
            plain(p); p.glow(x + 6., y + 1., 26., 6., 0x1d1838, 0.55); ink(p, 2.2);
            // people keep most of their own colour, and at night they walk in a pool of light
            let c = |v| mix(v, self.l.tint, self.l.k * 0.35);
            if self.l.lamps && self.l.k > 0.4 { plain(p); p.glow(x, y, 100., 17., 0xffc45a, 0.5); ink(p, 2.2); }
            rig::draw(p, x, y, Act::Walk, self.cam / Act::Walk.stride(), 0., &rig::Look { shirt: c(LOOK.shirt), legs: c(LOOK.legs), skin: c(LOOK.skin), hair: c(LOOK.hair), scarf: c(LOOK.scarf) });
        }
        if on(5) {
            // nearest: dark, simple, large. It frames the picture and must never hide the play
            plain(p);
            for (x, i) in self.repeat(240., 0., 1.6) {
                let c = mix(self.c(0x2f5a48, 0.), NIGHT, 0.35);
                for a in 0..5 { let (d, s) = ((a as f32 - 2.) * 13., (self.t * TAU + i as f32 + a as f32).sin() * 3.); let l = h * (0.17 - 0.03 * (a as f32 - 2.).abs()); p.shape(&[(x + d - 6., h + 6.), (x + d * 1.7 + s, h - l), (x + d + 6., h + 6.)], false, c); }
            }
        }
    }
}
