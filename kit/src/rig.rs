//! One body, posed in 3D and drawn in 2D. Turn it with `yaw` and every action exists from every side.
//! Body space: x forward, y up, z to the character's right. Units are art units; the ground is y = 0.
use crate::{atlas::Sprite, pen::{shade, Pen}};
use std::f32::consts::{PI, TAU};

pub type V = [f32; 3];
fn add(a: V, b: V) -> V { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn mul(a: V, k: f32) -> V { a.map(|v| v * k) }
fn dot(a: V, b: V) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn len(a: V) -> f32 { dot(a, a).sqrt() }
fn mix(a: f32, b: f32, k: f32) -> f32 { a + (b - a) * k }
fn mix3(a: V, b: V, k: f32) -> V { [mix(a[0], b[0], k), mix(a[1], b[1], k), mix(a[2], b[2], k)] }
/// Turn around the vertical axis, from forward toward the character's right.
fn turn(p: V, a: f32) -> V { [p[0] * a.cos() - p[2] * a.sin(), p[1], p[0] * a.sin() + p[2] * a.cos()] }

const THIGH: f32 = 20.;
const SHIN: f32 = 20.;
const ARM: f32 = 15.;
const TORSO: f32 = 27.;
const HEAD: f32 = 15.5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Item { None, Axe, Ball, Crate, Broom, Sword }

/// Everything a pose needs. Elbows and knees are solved, so they are not here.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    /// Hip: forward, height.
    pub hip: [f32; 2],
    /// Lean forward, turn of the chest, nod of the head, in radians.
    pub lean: f32,
    pub twist: f32,
    pub nod: f32,
    /// Ankles from the ground point under the body: left, right.
    pub feet: [V; 2],
    /// Hands from their shoulders: left, right.
    pub hands: [V; 2],
    /// Direction of the held tool: 0 forward, PI/2 up.
    pub tool: f32,
    /// Broom only: where its brush is, from the ground point under the body. Both hands are solved onto the shaft.
    pub tip: V,
    pub squash: f32,
}

pub const STAND: Pose = Pose { hip: [0., 40.], lean: 0.03, twist: 0., nod: 0., feet: [[0., 3., -6.], [0., 3., 6.]], hands: [[3., -27., -4.], [3., -27., 4.]], tool: 0.6, tip: [20., 2., 12.], squash: 1. };

impl Pose {
    pub fn mix(a: &Pose, b: &Pose, k: f32) -> Pose {
        let f = |x: f32, y: f32| mix(x, y, k);
        Pose {
            hip: [f(a.hip[0], b.hip[0]), f(a.hip[1], b.hip[1])],
            lean: f(a.lean, b.lean), twist: f(a.twist, b.twist), nod: f(a.nod, b.nod),
            feet: [mix3(a.feet[0], b.feet[0], k), mix3(a.feet[1], b.feet[1], k)],
            hands: [mix3(a.hands[0], b.hands[0], k), mix3(a.hands[1], b.hands[1], k)],
            tool: f(a.tool, b.tool), tip: mix3(a.tip, b.tip, k), squash: f(a.squash, b.squash),
        }
    }
}

/// Middle joint and reachable end of a two-bone limb. The joint bends toward `pole`.
pub fn bend(a: V, goal: V, l1: f32, l2: f32, pole: V) -> (V, V) {
    let d = sub(goal, a);
    let dist = len(d).clamp((l1 - l2).abs() + 0.01, l1 + l2 - 0.01);
    let dir = if len(d) > 1e-3 { mul(d, 1. / len(d)) } else { [0., -1., 0.] };
    let along = (l1 * l1 - l2 * l2 + dist * dist) / (2. * dist);
    let side = sub(pole, mul(dir, dot(pole, dir)));
    let side = mul(side, (l1 * l1 - along * along).max(0.).sqrt() / len(side).max(1e-3));
    (add(add(a, mul(dir, along)), side), add(a, mul(dir, dist)))
}

/// How to travel between two keys.
#[derive(Clone, Copy)]
pub enum Ease { Smooth, In, Out, Hold }
impl Ease {
    pub fn at(self, k: f32) -> f32 {
        match self { Ease::Smooth => k * k * (3. - 2. * k), Ease::In => k * k * k, Ease::Out => 1. - (1. - k).powi(3), Ease::Hold => 0. }
    }
}

/// The key poses of one action: (time 0..1, pose, how to leave it).
pub type Keys = Vec<(f32, Pose, Ease)>;

pub fn sample(keys: &[(f32, Pose, Ease)], t: f32) -> Pose {
    let i = keys.iter().rposition(|k| k.0 <= t).unwrap_or(0);
    let (a, b) = (&keys[i], &keys[(i + 1).min(keys.len() - 1)]);
    if b.0 <= a.0 { return a.1; }
    Pose::mix(&a.1, &b.1, a.2.at((t - a.0) / (b.0 - a.0)))
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act { Idle, Walk, Run, Jump, Chop, Throw, Lift, Carry, Hurt, Sweep, Slash, Punch, Cast }

impl Act {
    pub const ALL: [Act; 13] = [Act::Idle, Act::Walk, Act::Run, Act::Jump, Act::Chop, Act::Throw, Act::Lift, Act::Carry, Act::Hurt, Act::Sweep, Act::Slash, Act::Punch, Act::Cast];

    /// Name, seconds for one cycle, frames to bake, does it loop, and the distance travelled in one cycle.
    /// Move the character by exactly that distance and the feet do not slide.
    fn row(self) -> (&'static str, f32, usize, bool, f32) {
        match self {
            Act::Idle => ("idle", 2.4, 8, true, 0.),
            Act::Walk => ("walk", 0.9, 12, true, 60.),
            Act::Run => ("run", 0.56, 8, true, 116.),
            Act::Jump => ("jump", 0.9, 12, false, 0.),
            Act::Chop => ("chop", 1., 12, false, 0.),
            Act::Throw => ("throw", 1., 12, false, 0.),
            Act::Lift => ("lift", 1.2, 12, false, 0.),
            Act::Carry => ("carry", 1., 12, true, 48.),
            Act::Hurt => ("hurt", 0.7, 8, false, 0.),
            Act::Sweep => ("sweep", 1.4, 12, true, 0.),
            Act::Slash => ("slash", 0.7, 12, false, 0.),
            Act::Punch => ("punch", 0.5, 8, false, 0.),
            Act::Cast => ("cast", 1.2, 12, false, 0.),
        }
    }
    pub fn name(self) -> &'static str { self.row().0 }
    pub fn seconds(self) -> f32 { self.row().1 }
    pub fn frames(self) -> usize { self.row().2 }
    pub fn loops(self) -> bool { self.row().3 }
    pub fn stride(self) -> f32 { self.row().4 }

    pub fn item(self, t: f32) -> Item {
        match self {
            Act::Chop => Item::Axe,
            Act::Throw if t < 0.55 => Item::Ball, // let go on the release pose
            Act::Lift if t > 0.36 => Item::Crate, // hands close first
            Act::Carry => Item::Crate,
            Act::Sweep => Item::Broom,
            Act::Slash => Item::Sword,
            _ => Item::None,
        }
    }

    pub fn pose(self, t: f32) -> Pose {
        let t = if self.loops() { t.rem_euclid(1.) } else { t.clamp(0., 1.) };
        match self {
            Act::Idle => { let b = (t * TAU).sin(); Pose { hip: [0., 39.4 + b * 0.5], lean: 0.03 + b * 0.015, nod: b * 0.03, hands: [[3., -26.5 + b * 0.6, -5.], [3., -26.5 + b * 0.6, 5.]], ..STAND } }
            Act::Walk => gait(t, 60., 0.6, 9., 38.2, 1.3, 0.08, 15., STAND.hands),
            Act::Run => gait(t, 116., 0.36, 20., 36.5, 3.2, 0.34, 19., [[4., -14., -5.], [4., -14., 5.]]),
            Act::Carry => Pose { hands: [[17., -13., 3.], [17., -13., -3.]], lean: -0.1, twist: 0., ..gait(t, 48., 0.62, 7., 37., 1.2, 0., 0., STAND.hands) },
            Act::Sweep => on_broom(sample(&self.keys(), t)),
            _ => sample(&self.keys(), t),
        }
    }

    /// Key poses. A looping action ends on the pose it began with. `Smooth` stops at a key; to pass through one
    /// at speed, arrive with `In` and leave with `Out`.
    pub fn keys(self) -> Keys {
        use Ease::*;
        let s = STAND;
        let wide = |back: f32, front: f32| [[back, 3., -7.], [front, 3., 7.]];
        match self {
            Act::Jump => {
                let crouch = Pose { hip: [-3., 24.], lean: 0.62, nod: -0.3, hands: [[-15., -20., -6.], [-15., -20., 6.]], squash: 0.95, ..s };
                let push = Pose { hip: [3., 44.], lean: 0.1, nod: -0.25, feet: [[-4., 6., -6.], [-2., 6., 6.]], hands: [[20., 17., -6.], [20., 17., 6.]], squash: 1.07, ..s };
                let top = Pose { hip: [5., 74.], lean: 0.24, nod: 0.05, feet: [[-5., 46., -6.], [12., 50., 6.]], hands: [[21., 12., -12.], [-14., 17., 12.]], ..s };
                let reach = Pose { hip: [5., 50.], lean: 0.08, feet: [[3., 13., -6.], [8., 13., 6.]], hands: [[4., 20., -12.], [4., 20., 12.]], squash: 1.04, ..s };
                let land = Pose { hip: [3., 25.], lean: 0.5, nod: -0.15, feet: [[2., 3., -7.], [8., 3., 7.]], hands: [[8., -20., -12.], [8., -20., 12.]], squash: 0.93, ..s };
                vec![(0., s, Smooth), (0.2, crouch, In), (0.32, push, Out), (0.52, top, In), (0.68, reach, Smooth), (0.76, land, Smooth), (1., s, Smooth)]
            }
            Act::Chop => {
                let hold = |l: V, r: V| [l, r];
                let ready = Pose { feet: wide(-9., 10.), hip: [0., 37.], lean: 0.12, hands: hold([16., -13., 3.], [11., -17., -1.]), tool: 0.9, ..s };
                let up = Pose { feet: wide(-9., 10.), hip: [-5., 38.5], lean: -0.26, twist: 0.3, nod: -0.05, hands: hold([-1., 24., 4.], [-5., 21., -2.]), tool: 2.6, squash: 1.04, ..s };
                let hit = Pose { feet: wide(-11., 12.), hip: [5., 30.], lean: 0.72, twist: -0.15, nod: -0.2, hands: hold([20., -16., 3.], [16., -20., -1.]), tool: -0.5, squash: 0.95, ..s };
                let stuck = Pose { hip: [5., 29.], lean: 0.76, ..hit };
                vec![(0., ready, Smooth), (0.36, up, Smooth), (0.46, up, In), (0.58, hit, Out), (0.72, stuck, Smooth), (1., ready, Smooth)]
            }
            Act::Throw => {
                let ready = Pose { feet: wide(5., -5.), hands: [[12., -16., 0.], [12., -14., -2.]], ..s };
                let wind = Pose { hip: [-7., 36.], lean: -0.3, twist: 0.75, feet: [[13., 16., -5.], [-10., 3., 6.]], hands: [[20., 6., -4.], [-20., 11., 6.]], ..s };
                let go = Pose { hip: [7., 36.], lean: 0.3, twist: -0.35, feet: [[17., 3., -6.], [-12., 5., 6.]], hands: [[-6., -18., -8.], [21., 15., 2.]], squash: 1.03, ..s };
                let after = Pose { hip: [11., 33.], lean: 0.62, twist: -0.8, feet: [[17., 3., -6.], [-15., 9., 6.]], hands: [[-15., -12., -8.], [13., -21., -9.]], ..s };
                vec![(0., ready, Smooth), (0.36, wind, Smooth), (0.44, wind, In), (0.55, go, Out), (0.7, after, Smooth), (1., Pose { hands: s.hands, ..ready }, Smooth)]
            }
            Act::Lift => {
                let look = Pose { lean: 0.18, nod: 0.25, ..s };
                let down = Pose { hip: [-9., 19.], lean: 0.72, nod: -0.1, feet: [[-2., 3., -8.], [4., 3., 8.]], hands: [[17., -22., 3.], [17., -22., -3.]], ..s };
                let heave = Pose { hip: [-6., 24.], lean: 0.5, nod: -0.3, hands: [[15., -23., 3.], [15., -23., -3.]], squash: 0.96, ..down };
                let hold = Pose { hip: [-2., 39.], lean: -0.13, hands: [[17., -13., 3.], [17., -13., -3.]], ..s };
                vec![(0., s, Smooth), (0.12, look, Smooth), (0.36, down, Smooth), (0.5, heave, In), (0.76, Pose { lean: -0.2, ..hold }, Smooth), (1., hold, Smooth)]
            }
            Act::Hurt => {
                let hit = Pose { hip: [-9., 34.], lean: -0.5, nod: 0.5, twist: 0.3, feet: [[-4., 3., -7.], [9., 9., 7.]], hands: [[16., -4., -10.], [17., 2., 10.]], squash: 0.96, ..s };
                let catch = Pose { hip: [-13., 31.], lean: 0.25, nod: 0.2, feet: [[-20., 3., -7.], [1., 3., 7.]], hands: [[6., -20., -13.], [8., -19., 13.]], ..s };
                vec![(0., s, Out), (0.14, hit, Smooth), (0.26, hit, Smooth), (0.6, catch, Smooth), (1., Pose { hip: [-13., 40.], feet: [[-13., 3., -6.], [-13., 3., 6.]], ..s }, Smooth)]
            }
            Act::Sweep => {
                // the stroke goes along the right side, so the left foot leads. hands[0] only says where the shaft leans to
                let feet = [[13., 3., -7.], [-12., 3., 7.]];
                let back = Pose { hip: [-5., 37.], lean: 0.08, twist: 0.5, nod: 0.12, feet, hands: [[14., -9., 16.], STAND.hands[1]], tip: [-30., 2., 24.], ..s };
                let brush = Pose { hip: [2., 34.5], lean: 0.36, twist: 0.05, nod: 0.1, tip: [18., 1., 24.], hands: [[13., -12., 14.], STAND.hands[1]], ..back };
                let far = Pose { hip: [7., 34.], lean: 0.56, twist: -0.35, nod: 0., tip: [60., 3., 16.], hands: [[17., -12., 13.], STAND.hands[1]], ..back };
                let over = Pose { hip: [0., 37.5], lean: 0.2, twist: 0.1, tip: [14., 22., 26.], hands: [[13., -6., 14.], STAND.hands[1]], ..back };
                vec![(0., back, Smooth), (0.08, back, In), (0.26, brush, Out), (0.44, far, Smooth), (0.5, far, In), (0.74, over, Out), (1., back, Smooth)]
            }
            Act::Slash => {
                let ready = Pose { feet: wide(-10., 11.), hip: [-1., 36.], lean: 0.1, twist: -0.2, hands: [[12., -15., -5.], [15., -13., 3.]], tool: 0.75, ..s };
                let wind = Pose { hip: [-8., 35.], lean: -0.22, twist: 0.75, nod: 0.1, hands: [[17., -7., -6.], [-15., 13., 9.]], tool: 2.5, ..ready };
                let cut = Pose { feet: wide(-14., 21.), hip: [9., 30.], lean: 0.5, twist: -0.4, nod: -0.25, hands: [[-10., -14., -10.], [23., -3., 2.]], tool: -0.12, squash: 1.03, ..ready };
                let end = Pose { hip: [11., 28.], lean: 0.62, twist: -0.85, hands: [[-15., -11., -10.], [4., -25., -8.]], tool: -1.0, ..cut };
                vec![(0., ready, Smooth), (0.32, wind, Smooth), (0.42, wind, In), (0.5, cut, Out), (0.6, end, Smooth), (0.74, end, Smooth), (1., ready, Smooth)]
            }
            Act::Punch => {
                let guard = Pose { feet: wide(-9., 10.), hip: [-1., 36.], lean: 0.12, twist: -0.25, hands: [[15., -4., -4.], [11., -6., 4.]], ..s };
                let load = Pose { hip: [-6., 34.], lean: -0.05, twist: 0.6, hands: [[17., -2., -4.], [-7., -11., 6.]], ..guard };
                let hit = Pose { feet: wide(-14., 17.), hip: [8., 32.], lean: 0.4, twist: -0.7, nod: -0.2, hands: [[4., -9., -8.], [29., 1., 0.]], squash: 1.03, ..guard };
                vec![(0., guard, Smooth), (0.3, load, In), (0.42, hit, Hold), (0.6, hit, Smooth), (1., guard, Smooth)]
            }
            Act::Cast => {
                // gathers at the hip with both hands, then pushes it out from the back foot
                let gather = Pose { feet: wide(-12., 10.), hip: [-7., 31.], lean: -0.08, twist: 0.6, nod: 0.1, hands: [[4., -18., 4.], [-3., -19., 0.]], ..s };
                let full = Pose { hip: [-9., 29.], lean: -0.14, squash: 0.97, ..gather };
                let push = Pose { feet: wide(-17., 16.), hip: [7., 31.], lean: 0.34, twist: 0., nod: -0.2, hands: [[27., 1., 3.], [27., -3., -3.]], squash: 1.03, ..s };
                vec![(0., s, Smooth), (0.2, gather, Smooth), (0.5, full, In), (0.58, push, Out), (0.82, Pose { hip: [6., 31.], ..push }, Smooth), (1., s, Smooth)]
            }
            _ => vec![(0., self.pose(0.), Hold)],
        }
    }
}

const SHAFT: f32 = 76.;
/// How far up the shaft the left and the right hand hold it.
const HOLD: [f32; 2] = [59., 43.];
/// Put both hands on a shaft that stands on `tip` and leans to the left hand. The shaft keeps its length.
/// The same trick holds a spear, an oar or a spade: say where the end is, and solve the hands.
fn on_broom(mut p: Pose) -> Pose {
    let j = solve(&p);
    let d = sub(add(j.arms[0][0], p.hands[0]), p.tip);
    let d = mul(d, 1. / len(d).max(1e-3));
    for (i, up) in HOLD.into_iter().enumerate() { p.hands[i] = sub(add(p.tip, mul(d, up)), j.arms[i][0]); }
    p
}

/// Walking and running. While a foot is down it moves back at a constant speed: the speed of the ground.
#[allow(clippy::too_many_arguments)]
fn gait(t: f32, stride: f32, down: f32, lift: f32, hip: f32, bob: f32, lean: f32, swing: f32, hands: [V; 2]) -> Pose {
    let reach = stride * down / 2.;
    let foot = |p: f32, z: f32| {
        let p = p.rem_euclid(1.);
        if p < down { return [reach - stride * p, 3., z]; }
        let k = (p - down) / (1. - down);
        [mix(-reach, reach, Ease::Smooth.at(k)), 3. + lift * (k * PI).sin() * (1.25 - 0.5 * k), z]
    };
    // lowest just after the foot lands, highest between steps; twice in a cycle
    let up = -((t * 2. - 0.12) * TAU).cos() * bob;
    let s = (t * TAU).cos();
    let hand = |side: f32, h: V| [h[0] + side * s * swing, h[1] + (s * side).max(0.) * swing * 0.45, h[2]];
    Pose { hip: [0., hip + up], lean, twist: -s * 0.2, nod: -lean * 0.6, feet: [foot(t + 0.5, -4.5), foot(t, 4.5)], hands: [hand(1., hands[0]), hand(-1., hands[1])], ..STAND }
}

#[derive(Clone, Copy)]
pub struct Look { pub shirt: u32, pub legs: u32, pub skin: u32, pub hair: u32, pub scarf: u32 }
pub const LOOK: Look = Look { shirt: 0x3f7fb5, legs: 0x3d4663, skin: 0xf2c79b, hair: 0x5a332a, scarf: 0xe2574c };

/// Directions to bake; the other three are mirrored in the engine. 0 is to the right, PI/2 toward the viewer.
pub const VIEWS: [(&str, f32); 5] = [("back", -PI / 2.), ("backside", -PI / 4.), ("side", 0.), ("quarter", PI / 4.), ("front", PI / 2.)];

/// Every joint in body space.
pub struct Joints { pub hip: V, pub chest: V, pub neck: V, pub head: V, pub legs: [[V; 3]; 2], pub arms: [[V; 3]; 2] }

pub fn solve(p: &Pose) -> Joints {
    let hip = [p.hip[0], p.hip[1], 0.];
    let up = [p.lean.sin(), p.lean.cos(), 0.];
    let chest = add(hip, mul(up, TORSO * p.squash));
    let tilt = p.lean + p.nod;
    let neck = add(chest, mul(up, 3.));
    let head = add(neck, [tilt.sin() * HEAD, tilt.cos() * HEAD * 0.86, 0.]);
    let limb = |i: usize| {
        let z = if i == 0 { -1. } else { 1. };
        let top = add(hip, [0., 0., z * 5.]);
        let (knee, ankle) = bend(top, p.feet[i], THIGH, SHIN, [1., 0.15, z * 0.12]);
        let sh = add(chest, turn([0., -4., z * 11.], p.twist));
        let (elbow, hand) = bend(sh, add(sh, p.hands[i]), ARM, ARM, [-0.75, -0.6, z * 0.5]);
        ([top, knee, ankle], [sh, elbow, hand])
    };
    let (l, r) = (limb(0), limb(1));
    Joints { hip, chest, neck, head, legs: [l.0, r.0], arms: [l.1, r.1] }
}

/// Outline of a set of points.
fn hull(mut p: Vec<(f32, f32)>) -> Vec<(f32, f32)> {
    p.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let half = |it: &mut dyn Iterator<Item = &(f32, f32)>| {
        let mut h: Vec<(f32, f32)> = vec![];
        for &c in it {
            while h.len() > 1 && { let (a, b) = (h[h.len() - 2], h[h.len() - 1]); (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0) <= 0. } { h.pop(); }
            h.push(c);
        }
        h.pop();
        h
    };
    let mut a = half(&mut p.iter());
    a.extend(half(&mut p.iter().rev()));
    a
}

/// Draw one moment. (`x`, `y`) is the ground under the character.
pub fn draw(p: &mut Pen, x: f32, y: f32, act: Act, t: f32, yaw: f32, look: &Look) {
    let pose = act.pose(t);
    let j = solve(&pose);
    // a slightly raised camera: what is nearer sits lower on the screen
    let depth = |v: V| v[0] * yaw.sin() + v[2] * yaw.cos();
    let at = |v: V| (x + v[0] * yaw.cos() - v[2] * yaw.sin(), y - v[1] + depth(v) * 0.22);
    let line = p.line;
    let mut parts: Vec<(f32, u8, usize)> = vec![(0., 0, 0), (depth(j.head) * 0.2 + 1.5, 1, 0)];
    for i in 0..2 {
        parts.push((depth(j.legs[i][1]) * 0.6 - 3., 2, i));
        parts.push((depth(j.arms[i][1]) * 0.5 + depth(j.arms[i][2]) * 0.5 + if yaw.sin() > 0.3 { 2. } else { 0. }, 3, i));
    }
    let item = act.item(t);
    let mid = mul(add(j.arms[0][2], j.arms[1][2]), 0.5);
    let grip = if matches!(item, Item::Ball | Item::Sword) { j.arms[1][2] } else { mid };
    if item != Item::None { parts.push((depth(grip) + if item == Item::Crate { -0.5 } else { -0.2 }, 4, 0)); }
    parts.push((depth([-9., 0., 0.]), 5, 0));
    parts.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    for (d, kind, i) in parts {
        let far = |c: u32| if d < -2.5 { shade(c, -0.2) } else { c };
        match kind {
            0 => {
                let wide = |front: f32, side: f32| mix(side, front, (yaw + pose.twist * 0.6).sin().abs());
                let ((hx, hy), (cx, cy)) = (at(j.hip), at(j.chest));
                let l = ((cx - hx).powi(2) + (cy - hy).powi(2)).sqrt().max(1.);
                let n = (-(cy - hy) / l, (cx - hx) / l);
                let (ux, uy) = ((cx - hx) / l, (cy - hy) / l);
                let (top, low) = (wide(14.5, 10.5) / pose.squash, wide(13., 11.) / pose.squash);
                let q = |bx: f32, by: f32, w: f32, up: f32| (bx + n.0 * w + ux * up, by + n.1 * w + uy * up);
                p.shape(&[q(hx, hy, low, -7.), q(hx, hy, low * 1.05, 8.), q(cx, cy, top, -3.), q(cx, cy, top * 0.7, 4.), q(cx, cy, -top * 0.7, 4.), q(cx, cy, -top, -3.), q(hx, hy, -low * 1.05, 8.), q(hx, hy, -low, -7.)], true, look.shirt);
                let nk = at(j.neck);
                p.blob(nk.0, nk.1 + 2., wide(10.5, 9.5), 4.6, look.scarf);
            }
            1 => head(p, at(j.head), yaw + pose.twist * 0.35, pose.lean + pose.nod, look),
            2 => {
                let l = j.legs[i];
                p.limb(&l.map(at), 9.5, far(look.legs));
                // the toe drops while the foot is in the air
                let air = ((l[2][1] - 3.) / 12.).clamp(0., 1.);
                let toe = add(l[2], [8. - air * 2., -1.5 - air * 5., 0.]);
                p.limb(&[at(add(l[2], [-1.5, -0.5, 0.])), at(toe)], 7., far(0x4a3440));
            }
            3 => {
                let a = j.arms[i].map(at);
                p.limb(&a, 8.4, far(look.shirt));
                p.blob(a[2].0, a[2].1, 5., 5., far(look.skin));
            }
            4 => match item {
                Item::Ball => { let g = at(add(grip, [2., 3., 0.])); p.blob(g.0, g.1, 7., 7., 0xf0b541); }
                Item::Crate => {
                    let c = add(grip, [6., 3., 0.]);
                    let corner = |a: f32, b: f32, z: f32| at(add(c, [a * 11., b * 10., z * 12.]));
                    let mut face = |q: [V; 4], rgb: u32| p.shape(&q.map(|v| corner(v[0], v[1], v[2])), false, rgb);
                    // top, then the two sides that look at us
                    face([[-1., 1., -1.], [1., 1., -1.], [1., 1., 1.], [-1., 1., 1.]], 0xe0ad6b);
                    let e = yaw.sin();
                    if e.abs() > 0.05 { let s = e.signum(); face([[s, 1., -1.], [s, 1., 1.], [s, -1., 1.], [s, -1., -1.]], 0xb98549); }
                    if yaw.cos() > 0.05 { face([[-1., 1., 1.], [1., 1., 1.], [1., -1., 1.], [-1., -1., 1.]], 0xc9935a); }
                }
                Item::Axe => {
                    let d = [pose.tool.cos(), pose.tool.sin(), 0.];
                    let (a, b) = (add(grip, mul(d, -11.)), add(grip, mul(d, 31.)));
                    p.limb(&[at(a), at(b)], 4., 0x8a5a3c);
                    let e = [d[1], -d[0], 0.]; // the edge looks where the swing goes
                    let f = |along: f32, out: f32| at(add(add(grip, mul(d, along)), mul(e, out)));
                    p.shape(&[f(22., 1.), f(18., 13.), f(26., 15.5), f(33., 13.), f(30., 1.), f(30., -4.), f(22., -4.)], false, 0xc3cad6);
                }
                Item::Sword => {
                    let d = [pose.tool.cos(), pose.tool.sin(), 0.];
                    let e = [-d[1], d[0], 0.];
                    let f = |along: f32, out: f32| at(add(add(grip, mul(d, along)), mul(e, out)));
                    p.shape(&[f(5., -3.), f(38., -3.4), f(47., 0.), f(38., 3.4), f(5., 3.)], false, 0xdfe6f0);
                    p.limb(&[f(-7., 0.), f(4., 0.)], 4., 0x6a4433);
                    p.limb(&[f(5., -7.), f(5., 7.)], 3.6, 0xe2a83a);
                }
                Item::Broom => {
                    // from the upper hand through the lower one down to the floor
                    let (a, b) = (j.arms[0][2], j.arms[1][2]);
                    let d = sub(b, a);
                    let d = mul(d, 1. / len(d).max(1e-3));
                    let f = |k: f32| at(add(a, mul(d, k)));
                    p.limb(&[f(HOLD[0] - SHAFT), f(HOLD[0] - 16.)], 3.6, 0xb98549);
                    let (n, e) = (f(HOLD[0] - 19.), f(HOLD[0]));
                    let l = ((e.0 - n.0).powi(2) + (e.1 - n.1).powi(2)).sqrt().max(1.);
                    let (nx, ny) = (-(e.1 - n.1) / l, (e.0 - n.0) / l);
                    p.shape(&[(n.0 + nx * 3., n.1 + ny * 3.), (e.0 + nx * 11., e.1 + ny * 11.), (e.0 - nx * 11., e.1 - ny * 11.), (n.0 - nx * 3., n.1 - ny * 3.)], false, 0xe8c25a);
                    let m = |k: f32, w: f32| (n.0 + (e.0 - n.0) * k + nx * w, n.1 + (e.1 - n.1) * k + ny * w);
                    p.limb(&[m(0.22, 4.), m(0.22, -4.)], 3., 0xc8553d);
                    // the fingers close around the shaft
                    for h in [a, b] { let h = at(h); p.blob(h.0, h.1, 5., 5., look.skin); }
                }
                Item::None => {}
            },
            _ => {
                // the scarf arrives late: each piece is where the neck was a moment ago
                let run = act.stride() / act.seconds() / 100.;
                let back = |k: f32| {
                    let lag = k * 0.07 / act.seconds();
                    let was = solve(&act.pose(if act.loops() { t - lag } else { (t - lag).max(0.) })).neck;
                    let wave = ((t * act.seconds().ceil() - k * 0.16) * TAU).sin() * k * (0.7 + run);
                    at(add(was, [-7. - k * (2.5 + run * 5.), -k * (6. - run * 2.6).max(1.5) + wave, k * 0.6]))
                };
                // cloth does not stretch
                let mut rope = [back(0.); 4];
                for k in 1..4 {
                    let (a, b) = (rope[k - 1], back(k as f32));
                    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                    let fit = 11. / (dx * dx + dy * dy).sqrt().max(11.);
                    rope[k] = (a.0 + dx * fit, a.1 + dy * fit);
                }
                p.limb(&rope, 6., look.scarf);
            }
        }
        p.line = line;
    }
}

/// A ball with things placed on its surface, so turning it is free.
fn head(p: &mut Pen, c: (f32, f32), yaw: f32, tilt: f32, look: &Look) {
    let view = |v: V| {
        let v = [v[0] * tilt.cos() + v[1] * tilt.sin(), v[1] * tilt.cos() - v[0] * tilt.sin(), v[2]];
        let near = v[0] * yaw.sin() + v[2] * yaw.cos();
        ((v[0] * yaw.cos() - v[2] * yaw.sin(), -v[1] + near * 0.22), near)
    };
    let put = |v: V, r: f32| { let (q, near) = view(v); ((c.0 + q.0 * r, c.1 + q.1 * r), near) };
    p.blob(c.0, c.1, HEAD, HEAD * 0.97, look.skin);
    let line = p.line;
    let shadow = std::mem::replace(&mut p.shadow, false);
    p.line = 0.;
    for z in [-0.44, 0.44] {
        let (e, near) = put([0.8, -0.04, z], HEAD);
        if near > 0.12 { p.blob(e.0, e.1, 1.2 + near * 0.9, 2.7, p.ink); }
        let (k, near) = put([0.68, -0.36, z * 1.5], HEAD);
        if near > 0.3 { p.blob(k.0, k.1, 2.6 * near, 1.7, 0xef9a86); }
    }
    p.line = line;
    p.shadow = shadow;
    // hair is a cap around an axis up and back; we draw the part that faces us
    let axis = [-0.7f32, 0.714, 0.];
    let (u, w) = ([0.714f32, 0.7, 0.], [0., 0., 1.]);
    let mut pts = vec![];
    for a in 0..=9 {
        for b in 0..24 {
            let (a, b) = (a as f32 / 9. * 1.3, b as f32 / 24. * TAU);
            let v = add(mul(axis, a.cos()), add(mul(u, a.sin() * b.cos()), mul(w, a.sin() * b.sin())));
            let (q, near) = put(v, HEAD * 1.1);
            if near > -0.05 { pts.push(q); }
        }
    }
    if pts.len() > 2 {
        let h = hull(pts);
        let rough = std::mem::replace(&mut p.rough, 0.15);
        p.shape(&h, true, look.hair);
        p.rough = rough;
    }
}

/// Every frame of the chosen actions as sprites named `hero_<action>_<view>_<frame>`.
pub fn bake(acts: &[Act], views: &[(&str, f32)], scale: f32, look: &Look) -> Vec<Sprite> {
    let (w, h, gx, gy) = (160., 170., 80., 158.);
    let mut out = vec![];
    for &act in acts {
        for (view, yaw) in views {
            for f in 0..act.frames() {
                // a loop must not show its first frame twice
                let t = f as f32 / if act.loops() { act.frames() } else { act.frames() - 1 } as f32;
                let mut p = Pen::new("hero", w, h, scale); // one key for all: the line must not boil
                p.rough = 0.25;
                draw(&mut p, gx, gy, act, t, *yaw, look);
                out.push(Sprite::trim(&format!("hero_{}_{view}_{f:02}", act.name()), &p.pm, gx / w, gy / h));
            }
        }
    }
    out
}
