//! Trim, pack and describe sprites. Positions are even numbers: Godot may store MultiMesh custom data as
//! half floats, which hold every integer only up to 2048 and every even integer up to 4096.
use tiny_skia::Pixmap;

pub const MAX: u32 = 4096;
const PAD: u32 = 2;

pub struct Sprite {
    pub name: String,
    pub pm: Pixmap,
    /// Anchor in pixels from the top-left of the trimmed image. Use the feet, not the centre.
    pub ax: f32,
    pub ay: f32,
}

impl Sprite {
    /// Cut the empty border. `ax`, `ay` are 0..1 of the untrimmed image.
    pub fn trim(name: &str, pm: &Pixmap, ax: f32, ay: f32) -> Sprite {
        let (w, h) = (pm.width(), pm.height());
        let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
        for (i, p) in pm.pixels().iter().enumerate() {
            if p.alpha() > 0 {
                let (x, y) = (i as u32 % w, i as u32 / w);
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
            }
        }
        if x1 == 0 { (x0, y0, x1, y1) = (0, 0, 1, 1); }
        let mut out = Pixmap::new(x1 - x0, y1 - y0).unwrap();
        blit(&mut out, 0, 0, pm, x0, y0, x1 - x0, y1 - y0);
        Sprite { name: name.into(), pm: out, ax: ax * w as f32 - x0 as f32, ay: ay * h as f32 - y0 as f32 }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn blit(dst: &mut Pixmap, dx: u32, dy: u32, src: &Pixmap, sx: u32, sy: u32, w: u32, h: u32) {
    let (dw, sw) = (dst.width() as usize, src.width() as usize);
    for r in 0..h as usize {
        let (d, s) = (((dy as usize + r) * dw + dx as usize) * 4, ((sy as usize + r) * sw + sx as usize) * 4);
        dst.data_mut()[d..d + w as usize * 4].copy_from_slice(&src.data()[s..s + w as usize * 4]);
    }
}

/// Rows of similar height. Returns the sheet and its JSON index, or an error when it cannot fit.
pub fn pack(mut all: Vec<Sprite>) -> Result<(Pixmap, String), String> {
    if all.is_empty() { return Err("nothing to pack".into()); }
    // the name breaks ties, so the same input always gives the same sheet
    all.sort_by(|a, b| (b.pm.height(), b.pm.width(), &a.name).cmp(&(a.pm.height(), a.pm.width(), &b.name)));
    if let Some(d) = all.iter().enumerate().find_map(|(i, s)| all[..i].iter().any(|t| t.name == s.name).then_some(&s.name)) {
        return Err(format!("duplicate name {d}"));
    }
    let even = |v: u32| v.next_multiple_of(2);
    let mut side = 64;
    'grow: while side <= MAX {
        let (mut x, mut y, mut row, mut at) = (PAD, PAD, 0, Vec::new());
        for s in &all {
            let (w, h) = (even(s.pm.width() + PAD), even(s.pm.height() + PAD));
            if x + w > side { (x, y, row) = (PAD, y + row, 0); }
            if x + w > side || y + h > side { side *= 2; continue 'grow; }
            at.push((x, y));
            (x, row) = (x + w, row.max(h));
        }
        let height = (y + row).next_multiple_of(4);
        let mut sheet = Pixmap::new(side, height).unwrap();
        let mut json = format!("{{\"size\":[{side},{height}],\"sprites\":{{");
        for (i, (s, (x, y))) in all.iter().zip(at).enumerate() {
            let (w, h) = (s.pm.width(), s.pm.height());
            blit(&mut sheet, x, y, &s.pm, 0, 0, w, h);
            json += &format!("{}\n{:?}:[{x},{y},{w},{h},{:.1},{:.1}]", if i > 0 { "," } else { "" }, s.name, s.ax, s.ay);
        }
        return Ok((sheet, json + "\n}}\n"));
    }
    Err(format!("does not fit in {MAX}x{MAX}: split by scene"))
}

/// Every sprite on one page over a light and a dark half, so one look reviews them all.
pub fn contact(all: &[Sprite], cell: u32) -> Pixmap {
    let cols = (all.len() as f32).sqrt().ceil().max(1.) as u32;
    let rows = (all.len() as u32).div_ceil(cols).max(1);
    let mut out = Pixmap::new(cols * cell, rows * cell).unwrap();
    for (i, p) in out.data_mut().chunks_exact_mut(4).enumerate() {
        let v = if i as u32 % cell < cell / 2 { 232 } else { 58 };
        p.copy_from_slice(&[v, v, v, 255]);
    }
    for (i, s) in all.iter().enumerate() {
        let (w, h) = (s.pm.width() as f32, s.pm.height() as f32);
        let k = ((cell - 8) as f32 / w.max(h)).min(1.);
        let x = (i as u32 % cols * cell) as f32 + (cell as f32 - w * k) / 2.;
        let y = (i as u32 / cols * cell) as f32 + (cell as f32 - h * k) / 2.;
        let paint = tiny_skia::PixmapPaint { quality: tiny_skia::FilterQuality::Bilinear, ..Default::default() };
        out.draw_pixmap(0, 0, s.pm.as_ref(), &paint, tiny_skia::Transform::from_row(k, 0., 0., k, x, y), None);
    }
    out
}
