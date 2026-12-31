//! A pixel canvas: whole pixels, few colours, ordered dither, a tiny font. For games that want real pixel art.
use tiny_skia::Pixmap;

pub struct Px { pub w: i32, pub h: i32, pub buf: Vec<u32> }

/// Ordered dither threshold, 0..1.
pub fn bayer(x: i32, y: i32) -> f32 {
    const B: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    (B[((y & 3) * 4 + (x & 3)) as usize] as f32 + 0.5) / 16.
}
pub fn rnd(x: i32, y: i32, s: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77) ^ s.wrapping_mul(0xc2b2_ae3d);
    h = (h ^ h >> 15).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ h >> 12).wrapping_mul(0x297a_2d39);
    (h ^ h >> 15) as f32 / u32::MAX as f32
}

/// 3 x 5 letters, one octal digit per row.
const FONT: [(char, u16); 44] = [
    ('0', 0o75557), ('1', 0o26227), ('2', 0o71747), ('3', 0o71717), ('4', 0o55711), ('5', 0o74717), ('6', 0o74757), ('7', 0o71122), ('8', 0o75757), ('9', 0o75717),
    ('A', 0o25755), ('B', 0o65656), ('C', 0o34443), ('D', 0o65556), ('E', 0o74647), ('F', 0o74644), ('G', 0o34553), ('H', 0o55755), ('I', 0o72227), ('J', 0o11152), ('K', 0o55655), ('L', 0o44447), ('M', 0o57755), ('N', 0o65555), ('O', 0o25552), ('P', 0o65644), ('Q', 0o25563), ('R', 0o65655), ('S', 0o34216), ('T', 0o72222), ('U', 0o55557), ('V', 0o55552), ('W', 0o55775), ('X', 0o55255), ('Y', 0o55222), ('Z', 0o71247),
    ('.', 0o00002), (',', 0o00024), ('!', 0o22202), ('?', 0o61202), (':', 0o02020), ('/', 0o11244), ('-', 0o00700), ('+', 0o02720),
];

impl Px {
    pub fn new(w: i32, h: i32, c: u32) -> Px { Px { w, h, buf: vec![c; (w * h) as usize] } }
    pub fn set(&mut self, x: i32, y: i32, c: u32) { if x >= 0 && y >= 0 && x < self.w && y < self.h { self.buf[(y * self.w + x) as usize] = c; } }
    pub fn get(&self, x: i32, y: i32) -> u32 { self.buf[(y.clamp(0, self.h - 1) * self.w + x.clamp(0, self.w - 1)) as usize] }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) { for b in y..y + h { for a in x..x + w { self.set(a, b, c); } } }
    /// A panel: filled, with a border.
    pub fn panel(&mut self, x: i32, y: i32, w: i32, h: i32, fill: u32, edge: u32) { self.rect(x + 1, y, w - 2, h, edge); self.rect(x, y + 1, w, h - 2, edge); self.rect(x + 1, y + 1, w - 2, h - 2, fill); }
    pub fn line(&mut self, a: (i32, i32), b: (i32, i32), c: u32) {
        let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).max(1);
        for i in 0..=n { self.set(a.0 + ((b.0 - a.0) * i as i32 * 2 + n) / (2 * n), a.1 + ((b.1 - a.1) * i as i32 * 2 + n) / (2 * n), c); }
    }
    /// A ball, bush, hill or cloud: `tones` run from dark to light, chosen by the angle to a light at the upper left.
    /// `rough` breaks the outline (leaves), `dither` softens the steps between tones.
    pub fn orb(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, tones: &[u32], rough: f32, dither: f32) {
        for y in (cy - ry - 2.) as i32..=(cy + ry + 2.) as i32 { for x in (cx - rx - 2.) as i32..=(cx + rx + 2.) as i32 {
            let (a, b) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
            let d = (a * a + b * b).sqrt() + (rnd(x / 2, y / 2, 3) - 0.5) * rough;
            if d > 1. { continue; }
            let lit = (-a * 0.5 - b * 0.66 + (1. - d * d).max(0.).sqrt() * 0.56) * 0.5 + 0.5 + (rnd(x / 2, y / 2, 5) - 0.5) * rough * 1.4 + (bayer(x, y) - 0.5) * dither;
            self.set(x, y, tones[((lit * tones.len() as f32) as i32).clamp(0, tones.len() as i32 - 1) as usize]);
        } }
    }
    /// Bands from top to bottom, dithered into each other.
    pub fn sky(&mut self, y0: i32, y1: i32, tones: &[u32]) {
        for y in y0..y1 { for x in 0..self.w {
            let v = (y - y0) as f32 / (y1 - y0) as f32 * (tones.len() - 1) as f32 + (bayer(x, y) - 0.5) * 0.7;
            self.set(x, y, tones[v.round().clamp(0., tones.len() as f32 - 1.) as usize]);
        } }
    }
    /// Rows of letters; each letter is a colour in `pal`, anything else is clear.
    pub fn sprite(&mut self, x: i32, y: i32, rows: &[&str], pal: &[(char, u32)], flip: bool) {
        for (j, r) in rows.iter().enumerate() { let n = r.len() as i32; for (i, c) in r.chars().enumerate() {
            if let Some(p) = pal.iter().find(|p| p.0 == c) { self.set(x + if flip { n - 1 - i as i32 } else { i as i32 }, y + j as i32, p.1); }
        } }
    }
    pub fn text(&mut self, x: i32, y: i32, s: &str, c: u32) {
        for (i, ch) in s.chars().enumerate() {
            let Some(g) = FONT.iter().find(|g| g.0 == ch) else { continue };
            for r in 0..5 { for k in 0..3 { if g.1 >> ((4 - r) * 3 + 2 - k) & 1 == 1 { self.set(x + i as i32 * 4 + k, y + r, c); } } }
        }
    }
    /// Whole-number scaling, so every pixel stays square.
    pub fn big(&self, k: i32) -> Pixmap {
        let mut o = Pixmap::new((self.w * k) as u32, (self.h * k) as u32).unwrap();
        for (i, p) in o.data_mut().chunks_exact_mut(4).enumerate() {
            let c = self.get(i as i32 % (self.w * k) / k, i as i32 / (self.w * k) / k);
            p.copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]);
        }
        o
    }
}
