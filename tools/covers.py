#!/usr/bin/env python3
"""Lay out the covers in docs/covers from pictures made by the kit.

  cargo run --release --example game_looks -- <pics>    (in kit/: the twelve flat styles)
  cargo run --release --example styles -- <pics> 2      (in kit/: poses.png)
  cargo run --release --example effects -- <dir> 2.7    (in kit/: copy skill/056.png and talk/016.png to <pics>/skill.png, talk.png)
  godot --path examples/godot-3d-scene --resolution 960x540 looks.tscn -- --look=cel --shot=<pics>/cel.png   (and the other five)
  python3 tools/covers.py <pics> <chrome> [font.woff2 ...]

Text is laid out by a browser, so accents are right. Fonts are used, not copied into the repo.
"""
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

LOGO = '<svg class="logo" viewBox="0 0 64 64"><path d="M50 15.5A24 24 0 1 0 50 48.5" fill="none" stroke="#e2502f" stroke-width="10" stroke-linecap="round"/><path d="M34 17c1.5 7 11 10.5 11 20a11 11 0 0 1-22 0c0-4.5 2.5-7 4.5-9.5 1 2 2 3 3.5 3.5 1-5 .5-9.5 3-14z" fill="#ffb22e"/></svg>'
# file, what it is (English, Vietnamese), where to look in it (0 left .. 1 right)
STYLES = [
    ("platformer", "Pixel platformer", "Pixel đi cảnh", 0.32), ("rpg", "Top-down pixel RPG", "Pixel nhập vai nhìn từ trên", 0.5), ("handheld", "Old handheld, 4 shades", "Máy cầm tay cũ, 4 sắc độ", 0.5),
    ("isometric", "Isometric city", "Thành phố nghiêng 2:1", 0.5), ("cosy", "Cosy outlined 2D", "2D viền êm", 0.5), ("puzzle", "Glossy puzzle", "Xếp hình bóng bẩy", 0.5),
    ("silhouette", "Silhouette", "Bóng đen", 0.5), ("neon", "Neon vector", "Nét sáng", 0.5), ("fighter", "Versus fighter", "Đối kháng", 0.5),
    ("roguelike", "Text tiles", "Ô chữ", 0.5), ("racer", "Road by lines", "Đường đua vẽ từng dòng", 0.5), ("raycast", "Early 3D maze", "Mê cung 3D đời đầu", 0.5),
    ("voxel", "Voxel world", "Khối vuông", 0.42), ("retro", "Low-res 3D horror", "Kinh dị 3D ít điểm ảnh", 0.52), ("hd2d", "Pixel people, 3D world", "Người pixel, thế giới 3D", 0.36),
    ("cel", "Cel shading", "3D như hoạt hình", 0.5), ("realistic", "Realistic", "Tả thực", 0.4), ("kart", "Toy 3D", "3D đồ chơi", 0.5),
]
AT = {s[0]: s[3] for s in STYLES}
TEXT = {
    "en": dict(by="Research by", main="Teach your AI to make games", sub="Godot 4.8 and Rust, from first idea to release", looks="18 game art styles", d3="3D games from code", d3s="Six styles. No models, no textures to download", move="Motion with weight", moves="Thirteen actions, five sides, one skeleton", fx="Skills that hit", fxs="16 attacks, casting, cut-ins, damage numbers", talk="Dialogue that lives", talks="Speech bubbles, typed letters, feelings, choices", art="Drawn in code", arts="Pixel, vector or 3D: every screen is a command you can run"),
    "vi": dict(by="Nghiên cứu:", main="Dạy AI làm game", sub="Godot 4.8 và Rust, từ ý tưởng đến phát hành", looks="18 phong cách đồ họa game", d3="Game 3D bằng mã", d3s="Sáu phong cách. Không tải mô hình, không tải ảnh", move="Chuyển động có sức nặng", moves="Mười ba hành động, năm hướng, một bộ xương", fx="Kỹ năng có lực", fxs="16 đòn, tung chiêu, cắt cảnh, số sát thương", talk="Hộp thoại có hồn", talks="Bong bóng lời, chữ hiện dần, cảm xúc, lựa chọn", art="Vẽ bằng mã", arts="Pixel, nét hay 3D: mỗi màn hình là một lệnh chạy được"),
}
CSS = """*{margin:0;box-sizing:border-box}body{font-family:Cover,'Baloo 2',system-ui,sans-serif;color:#33291f;overflow:hidden;position:relative;background:#fff6e6}
h1{font-weight:800;line-height:1.02;letter-spacing:-.01em}p{font-weight:600;line-height:1.25}.a{position:absolute}.f{position:absolute;inset:0;background-size:cover;background-position:center}
.by{display:flex;align-items:center;gap:.4em;font-weight:700;white-space:nowrap}.logo{width:1.7em;height:1.7em;flex:none}.pill{background:#fff6e6;color:#33291f;border-radius:99px;padding:.3em .9em .3em .5em}"""


def by(t, size, style="", pill=True):
    return f'<div class="by a {"pill" if pill else ""}" style="font-size:{size}px;{style}">{LOGO}<span>{t["by"]} ceestudio.app</span></div>'


def slices(names, w, h, lean):
    """One game in each leaning slice, moved so that the important part is inside it."""
    out, n, wide = "", len(names), h * 16 / 9
    for i, name in enumerate(names):
        a, b = i * w / n, (i + 1) * w / n
        l0, l1 = (a + lean, a - lean) if i else (-9, -9)
        r0, r1 = (b + lean, b - lean) if i < n - 1 else (w + 9, w + 9)
        x = min(l1, l0, max((a + b) / 2 - AT[name] * wide, max(r0, r1) - wide))
        out += f'<div class="f" style="background:url({name}.png) {x:.0f}px 0/{wide:.0f}px {h}px no-repeat;clip-path:polygon({l0}px 0,{r0}px 0,{r1}px {h}px,{l1}px {h}px)"></div>'
        if i:
            out += f'<svg class="a" style="inset:0" width="{w}" height="{h}"><path d="M{l0} 0L{l1} {h}" stroke="#fff6e6" stroke-width="7"/></svg>'
    return out


def covers(t, lang):
    yield "main", 1280, 640, f'''<div class="a" style="left:0;top:0;width:1280px;height:452px;overflow:hidden">{slices(["platformer", "cel", "fighter", "hd2d", "isometric", "kart"], 1280, 452, 34)}</div>
<h1 class="a" style="left:52px;top:478px;font-size:78px">{t["main"]}</h1><p class="a" style="left:55px;top:570px;font-size:29px;color:#75665a">{t["sub"]}</p>{by(t, 27, "right:48px;top:572px", False)}'''
    order = [STYLES[i * 7 % 18][0] for i in range(18)]
    tiles = "".join(f'<div style="background:url({n}.png) center/cover;border-radius:10px"></div>' for n in order + order[:7])
    yield "looks", 1280, 640, f'''<div class="a" style="left:-130px;top:-150px;width:1560px;height:940px;display:grid;grid-template-columns:repeat(5,1fr);grid-auto-rows:1fr;gap:14px;transform:rotate(-7deg)">{tiles}</div>
<div class="a" style="left:50%;top:50%;transform:translate(-50%,-50%);background:#fff6e6;border-radius:30px;padding:30px 52px 26px;text-align:center;box-shadow:0 14px 50px #1d143066"><h1 style="font-size:66px;white-space:nowrap">{t["looks"]}</h1><div class="by" style="font-size:29px;justify-content:center;margin-top:12px">{LOGO}{t["by"]} ceestudio.app</div></div>'''
    yield "3d", 1280, 640, f'''<div class="a" style="left:0;top:0;width:1280px;height:452px;overflow:hidden">{slices(["voxel", "retro", "cel", "realistic"], 1280, 452, 34)}</div>
<h1 class="a" style="left:52px;top:478px;font-size:78px">{t["d3"]}</h1><p class="a" style="left:55px;top:570px;font-size:29px;color:#75665a">{t["d3s"]}</p>{by(t, 27, "right:48px;top:572px", False)}'''
    yield "motion", 1280, 640, f'''<div class="f" style="background:#ffb22e"></div><div class="a" style="left:0;right:0;bottom:0;height:128px;background:#e2502f"></div>
<h1 class="a" style="left:56px;top:46px;font-size:86px">{t["move"]}</h1><p class="a" style="left:60px;top:146px;font-size:31px">{t["moves"]}</p><img class="a" src="poses.png" style="left:0;bottom:76px;width:1280px">{by(t, 26, "right:48px;bottom:34px")}'''
    yield "effects", 1280, 640, f'''<div class="f" style="background-image:url(skill.png);background-position:center 76%"></div><div class="a" style="left:0;top:0;width:1280px;height:172px;background:#1d1533"></div>
<h1 class="a" style="left:54px;top:22px;font-size:80px;color:#fff6e6">{t["fx"]}</h1><p class="a" style="left:58px;top:112px;font-size:30px;color:#ffd98a">{t["fxs"]}</p>{by(t, 26, "right:48px;top:36px")}'''
    yield "talk", 1280, 640, f'''<div class="f" style="background-image:url(talk.png);background-position:center 30%"></div><div class="a" style="left:0;bottom:0;width:1280px;height:158px;background:#fff6e6"></div>
<h1 class="a" style="left:54px;bottom:62px;font-size:72px">{t["talk"]}</h1><p class="a" style="left:58px;bottom:22px;font-size:28px;color:#75665a">{t["talks"]}</p>{by(t, 26, "right:48px;bottom:24px", False)}'''
    yield "art", 1280, 640, f'''<div class="a" style="left:0;top:0;bottom:0;width:812px;background:url(cosy.png) center/cover"></div><div class="a" style="right:0;top:0;bottom:0;width:470px;background:#fff6e6"></div>
<h1 class="a" style="left:858px;top:92px;width:390px;font-size:84px">{t["art"]}</h1><p class="a" style="left:861px;bottom:134px;width:370px;font-size:29px;color:#75665a">{t["arts"]}</p>{by(t, 25, "left:856px;bottom:52px", False)}'''
    yield "wide", 1500, 500, f'''<div class="a" style="left:0;top:0;width:900px;height:500px;overflow:hidden">{slices(["neon", "voxel", "silhouette"], 900, 500, 38)}</div>
<h1 class="a" style="right:52px;top:62px;width:520px;text-align:right;font-size:86px">{t["main"]}</h1>{by(t, 28, "right:52px;bottom:48px", False)}'''
    yield "square", 1080, 1080, f'''<div class="a" style="left:0;top:0;width:1080px;height:760px;overflow:hidden">{slices(["cel", "rpg", "kart"], 1080, 760, 44)}</div>
<h1 class="a" style="left:60px;top:800px;width:960px;font-size:92px">{t["main"]}</h1>{by(t, 36, "left:58px;bottom:46px", False)}'''
    bands = "".join(f'<div class="a" style="left:0;width:1080px;top:{i * 337}px;height:330px;background:url({n}.png) center {y}/cover"></div>' for i, (n, y) in enumerate([("cel", "78%"), ("platformer", "60%"), ("hd2d", "56%"), ("kart", "62%")]))
    yield "tall", 1080, 1920, f'''{bands}<h1 class="a" style="left:64px;top:1412px;width:950px;font-size:128px">{t["main"]}</h1><p class="a" style="left:68px;bottom:178px;width:900px;font-size:42px;color:#75665a">{t["sub"]}</p>{by(t, 44, "left:62px;bottom:72px", False)}'''
    cells = "".join(f'<div><div style="aspect-ratio:16/9;background:url({n}.png) center/cover"></div><p style="font-size:21px;padding:5px 2px 0">{i}. {(en, vi)[lang == "vi"]}</p></div>' for i, (n, en, vi, _) in enumerate(STYLES, 1))
    yield "../styles/all", 1280, 1636, f'<div class="a" style="inset:16px;display:grid;grid-template-columns:repeat(3,1fr);gap:8px 14px">{cells}</div>'


def main():
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    pics, chrome, fonts = Path(sys.argv[1]).resolve(), sys.argv[2], [Path(f).resolve() for f in sys.argv[3:]]
    face = f"@font-face{{font-family:Cover;font-weight:400 800;src:{','.join(f'url({f.as_uri()})' for f in fonts[:1])}}}" if fonts else ""
    # a second file usually holds the accented letters
    if len(fonts) > 1:
        face += f"@font-face{{font-family:Cover;font-weight:400 800;src:url({fonts[1].as_uri()});unicode-range:U+0102-0103,U+0110-0111,U+0128-0129,U+0168-0169,U+01A0-01B0,U+0300-0309,U+0323,U+1EA0-1EF9}}"
    out = Path(__file__).resolve().parents[1] / "docs" / "covers"
    out.mkdir(parents=True, exist_ok=True)
    jobs = [(f"{name}{'' if lang == 'en' else '.' + lang}", w, h, body) for lang, t in TEXT.items() for name, w, h, body in covers(t, lang)]

    def shoot(job):
        path, w, h, body = job
        name = path.split("/")[-1]
        page = pics / f"_{name}.html"
        page.write_text(f'<!DOCTYPE html><meta charset="utf-8"><style>{face}{CSS}body{{width:{w}px;height:{h}px}}</style>{body}', "utf-8")
        with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as home:
            cmd = [chrome, "--headless", "--disable-gpu", "--hide-scrollbars", "--allow-file-access-from-files", f"--user-data-dir={home}", f"--window-size={w},{h}", f"--screenshot={pics / ('cover-' + name + '.png')}", page.as_uri()]
            target = pics / f"cover-{name}.png"
            target.unlink(missing_ok=True)
            # some versions of Chrome save the picture and then never exit
            try:
                subprocess.run(cmd, capture_output=True, timeout=12)
            except subprocess.TimeoutExpired:
                pass
        if not target.exists():
            return f"{name}: no picture"
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", str(target), "-q:v", "3", str(out / f"{path}.jpg")], check=True)

    with ThreadPoolExecutor(4) as pool:
        bad = [m for m in pool.map(shoot, jobs) if m]
    print("\n".join(bad) or f"{len(jobs)} pictures in docs")
    sys.exit(bool(bad))


if __name__ == "__main__":
    main()
