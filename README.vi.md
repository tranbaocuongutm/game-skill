<div align="center">

# game-skill

**Dạy AI của bạn làm video game vừa đẹp vừa nhanh.**<br>
Godot 4.8 và Rust, từ ý tưởng đầu tiên tới lần kiểm cuối.

[![CI](https://github.com/tranbaocuongutm/game-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/tranbaocuongutm/game-skill/actions/workflows/ci.yml)
[![MIT](https://img.shields.io/badge/licence-MIT-2a78d6)](LICENSE)
![Godot 4.8](https://img.shields.io/badge/Godot-4.8-478cbf)
![Rust](https://img.shields.io/badge/Rust-stable-b7410e)

[English](README.md) · Tiếng Việt

![Ba người bạn bên đống lửa lúc hoàng hôn, vẽ và chuyển động hoàn toàn bằng mã](docs/hero.gif)

<sub>Không có file ảnh vẽ sẵn, không dùng máy tạo ảnh. Cảnh này là [mã Rust](kit/examples/readme_art.rs).</sub>

</div>

## Bắt đầu

```bash
git clone https://github.com/tranbaocuongutm/game-skill
```

```bash
mkdir -p ~/.claude/skills && cp -r game-skill/skills/game-skill ~/.claude/skills/
```

Rồi nhờ AI, ví dụ:

> Dùng game-skill. Cảnh 2D của tôi bị giật khi có 3.000 hình.

> Dùng game-skill. Cho tôi ba ý tưởng game câu cá nhỏ, rồi phác thảo ý hay nhất.

AI khác có đọc [Agent Skills](https://agentskills.io) thì chép vào thư mục skill của nó. Còn lại thì chỉ nó đọc [AGENTS.md](AGENTS.md).

## Từ phác thảo tới hoàn thiện

Skill bắt AI làm theo thứ tự này, vì sai ở bước đầu thì sửa rẻ nhất.

| | |
|---|---|
| ![Mảng xám](docs/stage-1.png) | **1. Đậm nhạt.** Chỉ dùng màu xám. Liếc qua có thấy người không? |
| ![Màu phẳng](docs/stage-2.png) | **2. Màu.** Một bảng màu nhỏ. Màu nổi để dành cho chỗ quan trọng. |
| ![Mặt tối](docs/stage-3.png) | **3. Khối.** Một hướng sáng. Bóng ngả xanh, không bao giờ xám. |
| ![Nét và bóng đất](docs/stage-4.png) | **4. Nét và mặt đất.** Vật ở gần có nét viền, dưới chân có bóng. |
| ![Hoàn thiện](docs/stage-5.png) | **5. Ánh sáng và không khí.** Quầng sáng, lớp mờ xa, vài thứ nhỏ chuyển động. |

## Nhanh, có số đo

![Biểu đồ: mỗi hình một ảnh 26,4 ms, MultiMesh bằng GDScript 10,7, chung atlas 7,9, MultiMesh bằng Rust 4,4, chuyển động trong shader 4,2](docs/speed.svg)

Biểu đồ đo số mili giây mỗi khung khi vẽ 10.000 hình động, càng ngắn càng tốt. Gom hình vào chung một atlas đã được phần lớn lợi ích. MultiMesh ghi bằng GDScript, cách hay được khuyên, lại **chậm hơn** sprite thường. Bạn có thể tự chạy [phép đo](examples/godot-one-draw/README.md) trên máy mình.

## Mười giai đoạn, mỗi lúc một trang

| Giai đoạn | AI làm xong thì có |
|---|---|
| [Ý tưởng](skills/game-skill/references/idea.md) | một câu, một vòng chơi, một rủi ro |
| [Phác thảo](skills/game-skill/references/sketch.md) | khối xám mà chơi đã vui |
| [Vẽ](skills/game-skill/references/draw.md) | hình làm bằng mã, lần nào cũng giống nhau |
| [Phân loại](skills/game-skill/references/assets.md) | tên, atlas, nhóm tải |
| [Render](skills/game-skill/references/render.md) | mỗi khung hình nằm trong ngân sách |
| [Chuyển động](skills/game-skill/references/motion.md) | không gì tự hiện ra hay biến mất |
| [Giao diện, âm thanh](skills/game-skill/references/ui-audio.md) | đọc được trên điện thoại nhỏ |
| [Đánh giá](skills/game-skill/references/review.md) | ảnh được chấm điểm, ba chỗ cần sửa |
| [Hậu kiểm](skills/game-skill/references/verify.md) | bằng chứng là game chạy được |
| [Tự học](skills/game-skill/references/evolve.md) | skill tốt hơn lúc đầu |

Tra khi cần: [Godot 4.8](skills/game-skill/references/godot-48.md) · [Rust trong Godot](skills/game-skill/references/gdext.md) · [wgpu 31, Bevy 0.20](skills/game-skill/references/rust-engines.md) · [xuất web](skills/game-skill/references/web.md)

**Ít tốn token.** [Trang điều hướng](skills/game-skill/SKILL.md) khoảng 1.000 token. Mỗi trang còn lại dưới 1.800, chỉ mở khi tới giai đoạn đó. CI tự kiểm mức này.

## Bộ công cụ

Một lệnh Rust giúp AI kiểm ảnh bằng số trước, rồi mới tốn token để nhìn.

```bash
cd kit && cargo run --release -- demo /tmp/art
```

```bash
cargo run --release -- audit /tmp/art/contact.png
```

| Lệnh | Việc |
|---|---|
| `demo` | vẽ bộ hình mẫu, atlas và tờ xem chung |
| `pack` | cắt viền các file PNG rồi gom vào atlas |
| `sheet` | xếp mọi PNG lên một trang |
| `audit` | tương phản, bảng màu, độ phủ bằng số |
| `diff` | báo lỗi khi hình đổi quá nhiều |

## Đóng góp

Mỗi pull request một bài học, có bằng chứng. Đọc [cách skill tự học](skills/game-skill/references/evolve.md), rồi chạy:

```bash
python3 tools/test_check.py && python3 tools/check.py
```

[MIT](LICENSE) cho cả mã, chữ và hình.
