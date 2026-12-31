use game_kit::{atlas::{self, Sprite}, demo, measure};
use tiny_skia::{Color, Pixmap};

fn solid(name: &str, w: u32, h: u32, v: u8) -> Sprite {
    let mut p = Pixmap::new(w, h).unwrap();
    p.fill(Color::from_rgba8(v, v, v, 255));
    Sprite { name: name.into(), pm: p, ax: 0., ay: 0. }
}

fn rects(json: &str) -> Vec<[u32; 4]> {
    json.lines().filter_map(|l| l.split_once(":[")).filter(|(n, _)| !n.contains("size")).map(|(_, r)| {
        let v: Vec<f32> = r.trim_end_matches([']', ',']).split(',').map(|n| n.parse().unwrap()).collect();
        [v[0] as u32, v[1] as u32, v[2] as u32, v[3] as u32]
    }).collect()
}

#[test]
fn drawing_is_repeatable() {
    let (a, b) = (atlas::pack(demo::all(1.)).unwrap(), atlas::pack(demo::all(1.)).unwrap());
    assert_eq!(a.1, b.1);
    assert_eq!(a.0.data(), b.0.data());
}

#[test]
fn packed_sprites_never_touch_and_sit_on_even_pixels() {
    let all: Vec<_> = (0..200).map(|i| solid(&format!("s{i}"), 5 + i * 7 % 61, 3 + i * 13 % 47, 200)).collect();
    let (sheet, json) = atlas::pack(all).unwrap();
    let r = rects(&json);
    assert_eq!(r.len(), 200);
    for (i, a) in r.iter().enumerate() {
        assert!(a[0] % 2 == 0 && a[1] % 2 == 0);
        assert!(a[0] + a[2] <= sheet.width() && a[1] + a[3] <= sheet.height());
        for b in &r[..i] {
            let apart = a[0] + a[2] + 2 <= b[0] || b[0] + b[2] + 2 <= a[0] || a[1] + a[3] + 2 <= b[1] || b[1] + b[3] + 2 <= a[1];
            assert!(apart, "{a:?} {b:?}");
        }
    }
}

#[test]
fn pack_refuses_what_it_cannot_do() {
    assert!(atlas::pack(vec![]).is_err());
    assert!(atlas::pack(vec![solid("a", 4, 4, 0), solid("b", 9, 9, 0), solid("a", 5, 5, 0)]).is_err());
    assert!(atlas::pack(vec![solid("big", atlas::MAX, 8, 0)]).is_err());
}

#[test]
fn trim_keeps_the_anchor_on_the_same_pixel() {
    let mut p = Pixmap::new(20, 20).unwrap();
    p.fill_rect(tiny_skia::Rect::from_xywh(6., 4., 8., 12.).unwrap(), &Default::default(), Default::default(), None);
    let s = Sprite::trim("s", &p, 0.5, 0.8);
    assert_eq!((s.pm.width(), s.pm.height(), s.ax, s.ay), (8, 12, 4., 12.));
}

#[test]
fn diff_sees_a_change_and_ignores_none() {
    let (a, mut b) = (solid("a", 10, 10, 90).pm, solid("b", 10, 10, 90).pm);
    assert_eq!(measure::diff(&a, &b).unwrap().changed, 0.);
    b.data_mut()[0] = 255;
    assert_eq!(measure::diff(&a, &b).unwrap().changed, 1.);
    assert!(measure::diff(&a, &solid("c", 9, 10, 0).pm).is_err());
}

#[test]
fn audit_flags_a_flat_image_and_passes_the_demo() {
    assert!(!measure::audit(&solid("a", 10, 10, 90).pm).smells().is_empty());
    let page = atlas::pack(demo::all(2.)).unwrap().0;
    assert_eq!(measure::audit(&page).smells(), Vec::<&str>::new());
}

#[test]
fn audit_ignores_soft_edges_but_not_a_real_rainbow() {
    let scene = Pixmap::load_png("tests/scene.png").unwrap();
    assert_eq!(measure::audit(&scene).smells(), Vec::<&str>::new());
    let mut p = Pixmap::new(64, 4).unwrap();
    for (i, c) in p.data_mut().chunks_exact_mut(4).enumerate() {
        let x = (i % 64) as u8;
        c.copy_from_slice(&[(x & 3) * 80, (x >> 2 & 3) * 80, (x >> 4) * 80, 255]);
    }
    assert!(measure::audit(&p).smells().iter().any(|s| s.contains("palette")));
}

#[test]
fn texture_memory_counts_mipmaps_and_blocks() {
    assert_eq!(measure::gpu_bytes(4096, 4096, 32, false), 64 << 20);
    assert_eq!(measure::gpu_bytes(4, 2, 32, true), 4 * (8 + 2 + 1));
    assert_eq!(measure::gpu_bytes(5, 5, 8, false), 64); // two 4x4 blocks each way
    assert_eq!(measure::gpu_bytes(4, 4, 8, true), 48); // 4x4, 2x2 and 1x1 take a block each
    let png = solid("a", 7, 3, 9).pm.encode_png().unwrap();
    assert_eq!(measure::png_size(&png), Some((7, 3)));
    assert_eq!(measure::png_size(b"no"), None);
}

#[test]
fn feet_do_not_slide() {
    use game_kit::rig::Act;
    for act in [Act::Walk, Act::Run, Act::Carry] {
        for foot in 0..2 {
            let mut down = 0;
            for i in 0..200 {
                let (t, dt) = (i as f32 / 200., 1. / 200.);
                let (a, b) = (act.pose(t).feet[foot], act.pose(t + dt).feet[foot]);
                if a[1] > 3.001 || b[1] > 3.001 { continue; }
                down += 1;
                assert!((a[0] + t * act.stride() - b[0] - (t + dt) * act.stride()).abs() < 0.02, "{act:?} slides at {t}");
            }
            assert!(down > 60, "{act:?} never stands");
        }
    }
}

#[test]
fn limbs_keep_their_length_and_actions_join() {
    use game_kit::rig::{solve, Act};
    let d = |a: [f32; 3], b: [f32; 3]| (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt();
    for act in Act::ALL {
        for i in 0..=60 {
            let j = solve(&act.pose(i as f32 / 60.));
            for l in j.legs { assert!((d(l[0], l[1]) - 20.).abs() < 0.05 && (d(l[1], l[2]) - 20.).abs() < 0.05, "{act:?}"); }
            for l in j.arms { assert!((d(l[0], l[1]) - 15.).abs() < 0.05 && (d(l[1], l[2]) - 15.).abs() < 0.05, "{act:?}"); }
        }
        if act.loops() { assert!(d(act.pose(0.).feet[0], act.pose(0.9999).feet[0]) < 0.1, "{act:?} jumps at the loop"); }
    }
    // the crate is lifted into the pose it is carried in
    assert!(d(Act::Lift.pose(1.).hands[0], Act::Carry.pose(0.).hands[0]) < 0.1);
}

#[test]
fn baked_actions_are_the_same_each_time_and_fit() {
    use game_kit::rig::{bake, Act, LOOK, VIEWS};
    let make = || atlas::pack(bake(&Act::ALL, &VIEWS, 1., &LOOK)).unwrap();
    let ((a, ja), (b, jb)) = (make(), make());
    assert_eq!((ja.matches("hero_").count(), a.width() <= 2048), (Act::ALL.iter().map(|a| a.frames()).sum::<usize>() * VIEWS.len(), true));
    assert!(a.data() == b.data() && ja == jb);
}

#[test]
fn a_faint_glow_is_still_seen() {
    let mut p = game_kit::pen::Pen::new("g", 40., 40., 1.);
    p.glow(20., 20., 18., 18., 0xffffff, 0.05);
    assert!(p.pm.pixel(20, 20).unwrap().alpha() > 5);
}

#[test]
fn both_hands_stay_on_the_broom() {
    use game_kit::rig::{solve, Act};
    for i in 0..60 {
        let j = solve(&Act::Sweep.pose(i as f32 / 60.));
        let (a, b) = (j.arms[0][2], j.arms[1][2]);
        let d = (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f32>().sqrt();
        assert!((d - 16.).abs() < 1.5, "hands {d} apart at frame {i}");
    }
}

#[test]
fn every_look_is_steady_and_differs_from_the_others() {
    use game_kit::{pen::Pen, style};
    let mut p = Pen::new("s", 96., 64., 1.);
    (p.line, p.shadow, p.rough) = (0., false, 0.);
    p.rect(-2., -2., 100., 70., 0x7cc6cf);
    p.blob(40., 34., 20., 18., 0xe2502f);
    let all: Vec<_> = style::ALL.iter().map(|n| style::apply(n, &p.pm, 1.).unwrap()).collect();
    for (i, a) in all.iter().enumerate() {
        assert_eq!(a.data(), style::apply(style::ALL[i], &p.pm, 1.).unwrap().data(), "{}", style::ALL[i]);
        assert!(a.pixels().iter().all(|c| c.alpha() == 255), "{} leaves holes", style::ALL[i]);
        for (j, b) in all.iter().enumerate().skip(i + 1) { assert_ne!(a.data(), b.data(), "{} = {}", style::ALL[i], style::ALL[j]); }
    }
    assert!(style::apply("none", &p.pm, 1.).is_none());
}

/// Same time, same picture; each attack looks different; none is left on screen at the end.
#[test]
fn every_effect_is_steady_distinct_and_leaves() {
    let shot = |name: &str, t: f32| {
        let mut p = game_kit::pen::Pen::new("fx", 240., 150., 1.);
        game_kit::fx::draw(&mut p, name, (60., 80.), (170., 88.), 130., t);
        p.pm.data().to_vec()
    };
    let ink = |d: &[u8]| d.chunks(4).filter(|c| c[3] > 40).count();
    let mut seen = std::collections::HashSet::new();
    for name in game_kit::fx::ALL {
        let mid = shot(name, 0.4);
        assert_eq!(mid, shot(name, 0.4), "{name} is not steady");
        assert!(ink(&mid) > 60, "{name} shows nothing in the middle");
        assert!(ink(&shot(name, 0.995)) < 350, "{name} would pop out: {}", ink(&shot(name, 0.995)));
        assert_eq!(ink(&shot(name, 1.)), 0, "{name} stays");
        assert!(seen.insert(mid), "{name} looks like another");
    }
}
