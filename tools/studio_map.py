#!/usr/bin/env python3
"""Draw docs/studio.svg and docs/studio.vi.svg. Run it after adding or renaming a page: python3 tools/studio_map.py"""
from html import escape
from pathlib import Path

COLORS = ["#4a3aa7", "#2a78d6", "#1b7f79", "#b4561c", "#a33a6b", "#3f7d2a"]
EN = ("One studio, thirty-eight pages", "Every idea passes these desks. An agent opens only the page it needs.", "what was learned goes back to the start", [
    ("Direct", "which game, and why", "think, strategy, idea, studio"),
    ("Design", "what the player does", "levels, balance, story, feel"),
    ("Build", "how it works", "code, memory, actors, network"),
    ("Art", "how it looks", "styles, sketch, draw, draw2d, sprites, scenes, draw3d, models3d, action, effects, animate, motion, assets, render"),
    ("Interface", "how it speaks", "ui-audio, access"),
    ("Ship", "how it reaches people", "review, verify, builds, launch, live"),
])
VI = ("Một studio, ba mươi tám trang", "Ý tưởng nào cũng đi qua các bàn này. AI chỉ mở đúng trang nó cần.", "điều học được quay lại từ đầu", [
    ("Chỉ đạo", "làm game nào, vì sao", "tư duy, chiến lược, ý tưởng, studio"),
    ("Thiết kế", "người chơi làm gì", "màn chơi, cân bằng, cốt truyện, điều khiển"),
    ("Kỹ thuật", "chạy thế nào", "kiến trúc, bộ nhớ, nhân vật AI, nhiều người"),
    ("Mỹ thuật", "trông ra sao", "phong cách, phác thảo, vẽ bằng mã, vẽ 2D, sprite, bối cảnh, vẽ 3D, mô hình 3D, hành động, hiệu ứng, diễn hoạt, chuyển động, phân loại, render"),
    ("Giao diện", "nói với ai", "màn hình và tiếng, mọi người"),
    ("Phát hành", "tới tay ai", "đánh giá, hậu kiểm, phiên bản, ra mắt, vận hành"),
])


def make(title, sub, loop, desks):
    w, gap, left, step = 140, 12, 30, 29
    tall = 78 + step * max(len(d[2].split(", ")) for d in desks)
    end = 96 + tall
    o = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 {end + 66}" font-family="-apple-system,Segoe UI,Helvetica,Arial,sans-serif" role="img" aria-label="{escape(title)}">',
         f'<rect width="960" height="{end + 66}" rx="14" fill="#fcfcfb"/>',
         f'<text x="30" y="46" font-size="22" font-weight="600" fill="#1f1d2b">{title}</text><text x="30" y="71" font-size="15" fill="#5f5d6b">{sub}</text>']
    for i, (name, asks, pages) in enumerate(desks):
        x = left + i * (w + gap)
        mid = x + w // 2
        o.append(f'<rect x="{x}" y="96" width="{w}" height="{tall}" rx="10" fill="#f1f0ee"/><path d="M{x} 106a10 10 0 0 1 10 -10h{w - 20}a10 10 0 0 1 10 10v30h-{w}z" fill="{COLORS[i]}"/>'
                 f'<text x="{mid}" y="122" font-size="17" font-weight="600" fill="#fff" text-anchor="middle">{name}</text><text x="{mid}" y="157" font-size="12.5" fill="#5f5d6b" text-anchor="middle">{asks}</text>')
        for j, page in enumerate(pages.split(", ")):
            y = 168 + j * step
            o.append(f'<rect x="{x + 10}" y="{y}" width="{w - 20}" height="25" rx="6" fill="#fff" stroke="#dcdad6"/><text x="{mid}" y="{y + 17}" font-size="13.5" fill="#1f1d2b" text-anchor="middle">{page}</text>')
    a, b, half = left + w // 2, left + 5 * (w + gap) + w // 2, len(loop) * 3.6 + 12
    o.append(f'<path d="M{b} {end + 4}v22a8 8 0 0 1 -8 8H{a + 8}a8 8 0 0 1 -8 -8V{end + 10}" fill="none" stroke="#8b8895" stroke-width="2"/><path d="M{a - 6} {end + 14}l6 -9 6 9z" fill="#8b8895"/>'
             f'<rect x="{480 - half:.0f}" y="{end + 22}" width="{half * 2:.0f}" height="24" fill="#fcfcfb"/><text x="480" y="{end + 39}" font-size="14" fill="#5f5d6b" text-anchor="middle">{loop}</text></svg>')
    return "\n".join(o) + "\n"


if __name__ == "__main__":
    docs = Path(__file__).resolve().parents[1] / "docs"
    (docs / "studio.svg").write_text(make(*EN), "utf-8")
    (docs / "studio.vi.svg").write_text(make(*VI), "utf-8")
