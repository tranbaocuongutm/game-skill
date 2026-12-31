//! A small hand-drawn pen on top of tiny-skia. Same key, same wobble, on every machine.
use tiny_skia::*;

pub struct Pen {
    pub pm: Pixmap,
    scale: f32,
    seed: u32,
    /// How far lines wander, in art units. 0 gives clean vector edges.
    pub rough: f32,
    pub ink: u32,
    pub line: f32,
    /// Shade the lower right of each shape.
    pub shadow: bool,
}

/// FNV-1a, so an asset's name decides its wobble.
pub fn hash(key: &str) -> u32 {
    key.bytes().fold(0x811c_9dc5, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193)).max(1)
}

/// Lighten (`k` > 0) or darken (`k` < 0). Shadows lean blue and lights lean yellow, so shading never looks grey.
pub fn shade(rgb: u32, k: f32) -> u32 {
    let to = if k < 0. { [38., 30., 72.] } else { [255., 246., 214.] };
    let mut out = 0;
    for (i, t) in to.iter().enumerate() {
        let c = (rgb >> (16 - 8 * i) & 255) as f32;
        out = out << 8 | (c + (t - c) * k.abs().min(1.)).round() as u32;
    }
    out
}

impl Pen {
    pub fn new(key: &str, w: f32, h: f32, scale: f32) -> Pen {
        let size = |v: f32| (v * scale).ceil().max(1.) as u32;
        Pen { pm: Pixmap::new(size(w), size(h)).expect("bad size"), scale, seed: hash(key), rough: 0.7, ink: 0x2b2333, line: 2.2, shadow: true }
    }

    fn rnd(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f32 / u32::MAX as f32 * 2. - 1.
    }

    fn paint(rgb: u32, a: f32) -> Paint<'static> {
        let mut p = Paint { anti_alias: true, ..Default::default() };
        p.set_color_rgba8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, (a * 255.) as u8);
        p
    }

    /// Closed smooth shape through `pts`. Corners stay sharp when `round` is false.
    fn trace(&mut self, pts: &[(f32, f32)], round: bool) -> Option<Path> {
        let j: Vec<(f32, f32)> = pts.iter().map(|p| (p.0 + self.rnd() * self.rough, p.1 + self.rnd() * self.rough)).collect();
        let (n, mut b) = (j.len(), PathBuilder::new());
        let mid = |a: (f32, f32), c: (f32, f32)| ((a.0 + c.0) / 2., (a.1 + c.1) / 2.);
        if round {
            let m = mid(j[n - 1], j[0]);
            b.move_to(m.0, m.1);
            for i in 0..n {
                let m = mid(j[i], j[(i + 1) % n]);
                b.quad_to(j[i].0, j[i].1, m.0, m.1);
            }
        } else {
            b.move_to(j[0].0, j[0].1);
            j[1..].iter().for_each(|p| b.line_to(p.0, p.1));
        }
        b.close();
        b.finish()
    }

    /// Flat fill, a shadow clipped to the shape on the lower right, then the ink line.
    pub fn shape(&mut self, pts: &[(f32, f32)], round: bool, rgb: u32) {
        let Some(path) = self.trace(pts, round) else { return };
        let t = Transform::from_scale(self.scale, self.scale);
        self.pm.fill_path(&path, &Self::paint(rgb, 1.), FillRule::Winding, t, None);
        if self.shadow { self.shade_side(&path, rgb, t); }
        if self.line > 0. {
            let s = Stroke { width: self.line, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
            self.pm.stroke_path(&path, &Self::paint(self.ink, 1.), &s, t, None);
        }
    }

    fn shade_side(&mut self, path: &Path, rgb: u32, t: Transform) {
        let b = path.bounds();
        let mut mask = Mask::new(self.pm.width(), self.pm.height()).expect("mask");
        mask.fill_path(path, FillRule::Winding, true, t);
        // everything in the shape except a copy of it moved up and left
        let mut pb = PathBuilder::new();
        pb.push_rect(b);
        if let Some(lit) = path.clone().transform(Transform::from_translate(-b.width() * 0.16, -b.height() * 0.12)) { pb.push_path(&lit); }
        if let Some(p) = pb.finish() { self.pm.fill_path(&p, &Self::paint(shade(rgb, -0.32), 1.), FillRule::EvenOdd, t, Some(&mask)); }
    }

    pub fn blob(&mut self, x: f32, y: f32, rx: f32, ry: f32, rgb: u32) {
        let pts: Vec<_> = (0..10).map(|i| { let a = i as f32 * std::f32::consts::TAU / 10.; (x + rx * 1.05 * a.cos(), y + ry * 1.05 * a.sin()) }).collect();
        self.shape(&pts, true, rgb);
    }

    /// A bent limb, rope or branch: one thick line with a lit side, so joints never show a seam.
    pub fn limb(&mut self, pts: &[(f32, f32)], w: f32, rgb: u32) {
        let t = Transform::from_scale(self.scale, self.scale);
        let mut draw = |off: f32, w: f32, rgb: u32| {
            let mut b = PathBuilder::new();
            b.move_to(pts[0].0 - off, pts[0].1 - off);
            for i in 1..pts.len() {
                let (a, c) = (pts[i], pts[(i + 1).min(pts.len() - 1)]);
                // round the bend but keep the last point exact
                if i + 1 < pts.len() { let k = if i + 2 < pts.len() { 0.5 } else { 0.35 }; b.quad_to(a.0 - off, a.1 - off, a.0 + (c.0 - a.0) * k - off, a.1 + (c.1 - a.1) * k - off); } else { b.line_to(a.0 - off, a.1 - off); }
            }
            let s = Stroke { width: w, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
            if let Some(p) = b.finish() { self.pm.stroke_path(&p, &Self::paint(rgb, 1.), &s, t, None); }
        };
        if self.line > 0. { draw(0., w + self.line * 2. - 1., self.ink); }
        if self.shadow { draw(0., w - 1., shade(rgb, -0.32)); draw(w * 0.11, w * 0.74, rgb); } else { draw(0., w - 1., rgb); }
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, rgb: u32) {
        self.shape(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)], false, rgb);
    }

    /// Soft light or shadow: rings of a faint colour, so it needs no blur.
    pub fn glow(&mut self, x: f32, y: f32, rx: f32, ry: f32, rgb: u32, a: f32) {
        // a ring fainter than one step of 255 would vanish, so faint light gets fewer rings
        let rings = ((a * 180.) as usize).clamp(3, 40);
        for i in 0..rings {
            let k = 1. - i as f32 / rings as f32;
            let Some(r) = Rect::from_xywh(x - rx * k, y - ry * k, rx * k * 2., ry * k * 2.) else { continue };
            if let Some(p) = PathBuilder::from_oval(r) {
                self.pm.fill_path(&p, &Self::paint(rgb, (a / rings as f32 * 1.8).max(1.01 / 255.)), FillRule::Winding, Transform::from_scale(self.scale, self.scale), None);
            }
        }
    }
}
