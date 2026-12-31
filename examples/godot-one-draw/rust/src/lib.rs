use godot::classes::MultiMesh;
use godot::prelude::*;

struct Demo;

#[gdextension]
unsafe impl ExtensionLibrary for Demo {}

/// Fills a MultiMesh buffer natively. The engine sees one call per frame, not one per sprite.
#[derive(GodotClass)]
#[class(init, base = RefCounted)]
struct RustFill {
    /// x, y, phase, then the atlas entry: x, y, w, h, anchor x, anchor y
    items: Vec<[f32; 9]>,
    buf: PackedFloat32Array,
}

#[godot_api]
impl RustFill {
    #[func]
    fn set_items(&mut self, flat: PackedFloat32Array) {
        self.items = flat.as_slice().chunks_exact(9).map(|c| c.try_into().unwrap()).collect();
        self.buf.resize(self.items.len() * 16);
    }

    #[func]
    fn fill(&mut self, mut mesh: Gd<MultiMesh>, t: f32, k: f32) {
        for (o, i) in self.buf.as_mut_slice().chunks_exact_mut(16).zip(&self.items) {
            let [x, y, phase, u, v, w, h, ax, ay] = *i;
            let x = x + (t * 2. + phase).sin() * 3.;
            o.copy_from_slice(&[w * k, 0., 0., x - ax * k, 0., h * k, 0., y - ay * k, 1., 1., 1., 1., u, v, w, h]);
        }
        mesh.set_buffer(&self.buf);
    }
}
