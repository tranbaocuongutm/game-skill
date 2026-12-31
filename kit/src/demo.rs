//! Sample art: replace these functions with your own. Each asset is a name, a size, an anchor and a drawing.
use crate::{atlas::Sprite, pen::Pen};

const LEAF: [u32; 3] = [0x4f9d69, 0x7fb552, 0xd98e3f];

pub fn all(scale: f32) -> Vec<Sprite> {
    let mut out = Vec::new();
    let mut add = |name: String, w: f32, h: f32, draw: &dyn Fn(&mut Pen)| {
        let mut p = Pen::new(&name, w, h, scale);
        draw(&mut p);
        out.push(Sprite::trim(&name, &p.pm, 0.5, 0.96));
    };
    for (i, c) in LEAF.iter().enumerate() {
        add(format!("tree_{i}"), 96., 130., &|p| {
            p.shape(&[(42., 74.), (54., 74.), (58., 124.), (38., 124.)], false, 0x8a5a3c);
            p.blob(30., 58., 24., 22., *c);
            p.blob(66., 56., 24., 23., *c);
            p.blob(48., 34., 28., 26., *c);
        });
        add(format!("rock_{i}"), 60., 42., &|p| p.shape(&[(6., 38.), (10. + i as f32 * 3., 16.), (28., 6.), (48., 14.), (55., 38.)], false, 0x9a96a8));
    }
    for (i, c) in [0xe2574c, 0x3f7fb5, 0xf0b541].into_iter().enumerate() {
        add(format!("walker_{i}"), 52., 84., &|p| {
            p.rect(17., 58., 7., 21., 0x3d4663);
            p.rect(28., 58., 7., 21., 0x3d4663);
            p.shape(&[(13., 36.), (39., 36.), (41., 63.), (11., 63.)], true, c);
            p.blob(26., 22., 15., 15., 0xf2c79b);
            p.shape(&[(10., 18.), (14., 5.), (38., 5.), (42., 18.), (26., 12.)], true, 0x4a2f2a);
        });
    }
    out
}
