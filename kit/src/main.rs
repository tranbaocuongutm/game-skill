use game_kit::{atlas::{self, Sprite}, demo, measure, rig};
use std::{error::Error, fs, path::Path};
use tiny_skia::Pixmap;

const HELP: &str = "game-kit demo  <out dir> [scale]     draw the sample art, atlas and contact sheet
game-kit actions <out dir> [scale]     bake one character: 10 actions from 5 sides
game-kit pack  <png dir> <out dir>       trim and pack PNG files (anchor: bottom centre)
game-kit sheet <png dir> <out.png>       every PNG on one page
game-kit diff  <a.png> <b.png> [max %] [map.png]   exit 1 when more pixels changed than allowed (0.5)
game-kit style <in.png> <out dir> [scale] [name]   a flat drawing in 18 looks, or in one
game-kit look  <in.png> <out.png>     the same picture in colour, grey, black and tiny: the four eye tests
game-kit audit <file.png>...             contrast, palette and coverage as numbers
game-kit mem   <dir> [limit MB]          GPU memory of every PNG below a folder; exit 1 above the limit";

fn load(dir: &str) -> Result<Vec<Sprite>, Box<dyn Error>> {
    let mut files: Vec<_> = fs::read_dir(dir)?.filter_map(|f| f.ok().map(|f| f.path())).filter(|p| p.extension().is_some_and(|e| e == "png")).collect();
    files.sort();
    files.iter().map(|f| Ok(Sprite::trim(&f.file_stem().unwrap().to_string_lossy(), &Pixmap::load_png(f)?, 0.5, 1.))).collect()
}

fn save(all: Vec<Sprite>, dir: &str) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(dir)?;
    let (n, sheet) = (all.len(), atlas::contact(&all, 160));
    sheet.save_png(Path::new(dir).join("contact.png"))?;
    let (pm, json) = atlas::pack(all)?;
    pm.save_png(Path::new(dir).join("atlas.png"))?;
    fs::write(Path::new(dir).join("atlas.json"), json)?;
    println!("{n} sprites, atlas {}x{}", pm.width(), pm.height());
    Ok(())
}

fn pngs(dir: &Path, out: &mut Vec<std::path::PathBuf>) -> std::io::Result<()> {
    for e in fs::read_dir(dir)? {
        let e = e?;
        let name = e.file_name();
        if e.file_type()?.is_dir() {
            if !name.to_string_lossy().starts_with('.') && name != "target" { pngs(&e.path(), out)?; }
        } else if e.path().extension().is_some_and(|x| x == "png") { out.push(e.path()); }
    }
    Ok(())
}

fn mem(dir: &str, limit: Option<f64>) -> Result<(), Box<dyn Error>> {
    let mut files = Vec::new();
    pngs(Path::new(dir), &mut files)?;
    let mut rows = Vec::new();
    for f in files {
        use std::io::Read;
        let mut head = Vec::new();
        fs::File::open(&f)?.take(24).read_to_end(&mut head)?;
        match measure::png_size(&head) {
            Some((w, h)) => rows.push((measure::gpu_bytes(w, h, 32, true), measure::gpu_bytes(w, h, 8, true), w, h, f)),
            None => eprintln!("not a PNG: {}", f.display()),
        }
    }
    rows.sort_by(|a, b| b.0.cmp(&a.0).then(a.4.cmp(&b.4)));
    let mb = |b: u64| b as f64 / 1048576.;
    for r in rows.iter().take(10) { println!("{:8.2} MB  {}x{}  {}", mb(r.0), r.2, r.3, r.4.display()); }
    let (raw, packed) = rows.iter().fold((0, 0), |s, r| (s.0 + r.0, s.1 + r.1));
    println!("{} files, all loaded: {:.1} MB uncompressed, {:.1} MB as BC7 or ASTC 4x4, mipmaps included", rows.len(), mb(raw), mb(packed));
    if limit.is_some_and(|l| mb(raw) > l) { eprintln!("over the limit of {} MB", limit.unwrap()); std::process::exit(1) }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        ["demo", out] => save(demo::all(2.), out),
        ["demo", out, scale] => save(demo::all(scale.parse()?), out),
        ["actions", out, ref rest @ ..] => save(rig::bake(&rig::Act::ALL, &rig::VIEWS, rest.first().map_or(Ok(1.), |s| s.parse())?, &rig::LOOK), out),
        ["pack", dir, out] => save(load(dir)?, out),
        ["sheet", dir, out] => Ok(atlas::contact(&load(dir)?, 160).save_png(out)?),
        ["diff", a, b, ref rest @ ..] => {
            let d = measure::diff(&Pixmap::load_png(a)?, &Pixmap::load_png(b)?)?;
            let max: f64 = rest.first().map_or(Ok(0.5), |v| v.parse())?;
            if let Some(map) = rest.get(1) { d.map.save_png(map)?; }
            println!("changed {:.3}% (limit {max}%), mean {:.3}/255", d.changed, d.mean);
            if d.changed > max { std::process::exit(1) }
            Ok(())
        }
        ["mem", dir] => mem(dir, None),
        ["mem", dir, limit] => mem(dir, Some(limit.parse()?)),
        ["style", src, out, ref rest @ ..] => {
            let (flat, u) = (Pixmap::load_png(src)?, rest.first().map_or(Ok(1.), |v| v.parse::<f32>())?);
            let names: Vec<&str> = match rest.get(1) { Some(n) => vec![n], None => game_kit::style::ALL.to_vec() };
            std::fs::create_dir_all(out)?;
            for n in names {
                let pic = game_kit::style::apply(n, &flat, u).ok_or_else(|| format!("no look called {n}; there are: {}", game_kit::style::ALL.join(", ")))?;
                pic.save_png(format!("{out}/{n}.png"))?;
            }
            Ok(())
        }
        ["look", src, out] => Ok(measure::look(&Pixmap::load_png(src)?).save_png(out)?),
        ["audit", ref files @ ..] if !files.is_empty() => {
            for f in files {
                let a = measure::audit(&Pixmap::load_png(f)?);
                println!("{f}: cover {:.1}% luma {}..{} colours {} flat {:.0}% {}", a.cover, a.dark, a.light, a.colours, a.flat, a.smells().join("; "));
            }
            Ok(())
        }
        _ => { eprintln!("{HELP}"); std::process::exit(2) }
    }
}
