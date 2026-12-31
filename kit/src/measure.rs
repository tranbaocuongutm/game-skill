//! Numbers that replace looking: cheap for an agent, and the same every time.
use tiny_skia::Pixmap;

pub struct Diff { pub mean: f64, pub changed: f64, pub map: Pixmap }

/// `changed` is the percentage of pixels with a channel off by more than 24 out of 255.
pub fn diff(a: &Pixmap, b: &Pixmap) -> Result<Diff, String> {
    if (a.width(), a.height()) != (b.width(), b.height()) {
        return Err(format!("sizes differ: {}x{} and {}x{}", a.width(), a.height(), b.width(), b.height()));
    }
    let mut map = Pixmap::new(a.width(), a.height()).unwrap();
    let (mut sum, mut bad) = (0u64, 0u64);
    for ((p, q), m) in a.data().chunks_exact(4).zip(b.data().chunks_exact(4)).zip(map.data_mut().chunks_exact_mut(4)) {
        let worst = (0..4).map(|c| { let d = p[c].abs_diff(q[c]); sum += d as u64; d }).max().unwrap();
        bad += (worst > 24) as u64;
        m.copy_from_slice(&if worst > 24 { [255, 0, 80, 255] } else { let v = p[1] / 4; [v, v, v, 255] });
    }
    let n = (a.width() * a.height()) as f64;
    Ok(Diff { mean: sum as f64 / n / 4., changed: bad as f64 * 100. / n, map })
}

pub struct Audit { pub cover: f64, pub dark: u8, pub light: u8, pub colours: usize, pub flat: f64 }

impl Audit {
    /// Empty when nothing looks wrong. These are smells to look into, not proof.
    pub fn smells(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.cover < 1. { out.push("almost empty"); }
        if self.light.saturating_sub(self.dark) < 60 { out.push("weak contrast: 5%..95% luma range is under 60"); }
        if self.flat > 97. { out.push("one colour fills nearly everything"); }
        if self.colours > 48 { out.push("many hues and tones: check the palette"); }
        out
    }
}

/// `colours` counts 4-bit-per-channel buckets that cover at least 0.5% of the drawn pixels, so soft edges do not count.
pub fn audit(p: &Pixmap) -> Audit {
    let (mut hist, mut bins, mut drawn) = ([0u64; 256], std::collections::HashMap::<u16, u64>::new(), 0u64);
    for c in p.pixels().iter().filter(|c| c.alpha() > 127).map(|c| c.demultiply()) {
        let (r, g, b) = (c.red() as u32, c.green() as u32, c.blue() as u32);
        hist[((r * 54 + g * 183 + b * 19) >> 8) as usize] += 1;
        *bins.entry(((r >> 4) << 8 | (g >> 4) << 4 | b >> 4) as u16).or_default() += 1;
        drawn += 1;
    }
    let at = |f: f64| { let (mut n, want) = (0, (drawn as f64 * f) as u64); hist.iter().position(|h| { n += h; n > want }).unwrap_or(0) as u8 };
    let base = drawn.max(1) as f64;
    Audit {
        cover: drawn as f64 * 100. / (p.width() * p.height()) as f64,
        dark: at(0.05), light: at(0.95),
        colours: bins.values().filter(|n| **n as f64 / base >= 0.005).count(),
        flat: bins.values().max().copied().unwrap_or(0) as f64 * 100. / base,
    }
}

/// Bytes a texture takes on the GPU, mipmaps included. The size of the PNG file says nothing about this.
pub fn gpu_bytes(w: u32, h: u32, bits_per_pixel: u64, mipmaps: bool) -> u64 {
    let (mut w, mut h, mut sum) = (w.max(1) as u64, h.max(1) as u64, 0);
    loop {
        // block formats store whole 4x4 blocks
        let (bw, bh) = if bits_per_pixel < 32 { (w.next_multiple_of(4), h.next_multiple_of(4)) } else { (w, h) };
        sum += bw * bh * bits_per_pixel / 8;
        if !mipmaps || (w == 1 && h == 1) { return sum; }
        (w, h) = ((w / 2).max(1), (h / 2).max(1));
    }
}

/// Width and height from a PNG header, without decoding the picture.
pub fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    let n = |i: usize| Some(u32::from_be_bytes(bytes.get(i..i + 4)?.try_into().ok()?));
    (bytes.starts_with(b"\x89PNG\r\n\x1a\n") && bytes.get(12..16)? == b"IHDR").then_some(())?;
    Some((n(16)?, n(20)?))
}
