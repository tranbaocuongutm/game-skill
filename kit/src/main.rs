use game_kit::{atlas::{self, Sprite}, demo, measure};
use std::{error::Error, fs, path::Path};
use tiny_skia::Pixmap;

const HELP: &str = "game-kit demo  <out dir> [scale]     draw the sample art, atlas and contact sheet
game-kit pack  <png dir> <out dir>       trim and pack PNG files (anchor: bottom centre)
game-kit sheet <png dir> <out.png>       every PNG on one page
game-kit diff  <a.png> <b.png> [max %] [map.png]   exit 1 when more pixels changed than allowed (0.5)
game-kit audit <file.png>...             contrast, palette and coverage as numbers";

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

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        ["demo", out] => save(demo::all(2.), out),
        ["demo", out, scale] => save(demo::all(scale.parse()?), out),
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
