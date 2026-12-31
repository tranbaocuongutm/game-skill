<div align="center">

[![Dạy AI làm game. Nghiên cứu: ceestudio.app](docs/covers/main.vi.jpg)](https://ceestudio.app)

# game-skill

**Dạy AI của bạn làm video game vừa đẹp vừa nhanh.**<br>
Cả một studio gói trong những trang nhỏ: Godot 4.8 và Rust, từ ý tưởng đầu tiên tới sau phát hành.

[![CI](https://github.com/tranbaocuongutm/game-skill/actions/workflows/ci.yml/badge.svg)](https://github.com/tranbaocuongutm/game-skill/actions/workflows/ci.yml)
[![MIT](https://img.shields.io/badge/licence-MIT-2a78d6)](LICENSE)
![Godot 4.8](https://img.shields.io/badge/Godot-4.8-478cbf)
![Rust](https://img.shields.io/badge/Rust-stable-b7410e)

[English](README.md) · Tiếng Việt · Nghiên cứu: [ceestudio.app](https://ceestudio.app)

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

## 18 phong cách đồ họa game

Góc nhìn, độ phân giải, bảng màu, nét, ánh sáng và giao diện được chọn cùng nhau. [Trang này](skills/game-skill/references/styles.md) chỉ khi nào chọn kiểu nào và tốn công ở đâu. Màn hình nào cũng do mã trong repo vẽ: mười hai cái bằng Rust, sáu cái 3D bằng Godot.

| | | |
|---|---|---|
| ![Pixel đi cảnh](docs/styles/platformer.png)<br>**Pixel đi cảnh** | ![Pixel nhập vai nhìn từ trên](docs/styles/rpg.png)<br>**Pixel nhập vai nhìn từ trên** | ![Máy cầm tay cũ, 4 sắc độ](docs/styles/handheld.png)<br>**Máy cầm tay cũ, 4 sắc độ** |
| ![Thành phố nghiêng 2:1](docs/styles/isometric.png)<br>**Thành phố nghiêng 2:1** | ![2D viền êm](docs/styles/cosy.png)<br>**2D viền êm** | ![Xếp hình bóng bẩy](docs/styles/puzzle.png)<br>**Xếp hình bóng bẩy** |
| ![Bóng đen](docs/styles/silhouette.png)<br>**Bóng đen** | ![Nét sáng](docs/styles/neon.png)<br>**Nét sáng** | ![Đối kháng](docs/styles/fighter.png)<br>**Đối kháng** |
| ![Ô chữ](docs/styles/roguelike.png)<br>**Ô chữ** | ![Đường đua vẽ từng dòng](docs/styles/racer.png)<br>**Đường đua vẽ từng dòng** | ![Mê cung 3D đời đầu](docs/styles/raycast.png)<br>**Mê cung 3D đời đầu** |
| ![Khối vuông](docs/styles/voxel.png)<br>**Khối vuông** | ![Kinh dị 3D ít điểm ảnh](docs/styles/retro.png)<br>**Kinh dị 3D ít điểm ảnh** | ![Người pixel, thế giới 3D](docs/styles/hd2d.png)<br>**Người pixel, thế giới 3D** |
| ![3D như hoạt hình](docs/styles/cel.png)<br>**3D như hoạt hình** | ![Tả thực](docs/styles/realistic.png)<br>**Tả thực** | ![3D đồ chơi](docs/styles/kart.png)<br>**3D đồ chơi** |

## Đòn đánh, kỹ năng, hộp thoại

| | |
|---|---|
| ![Mười sáu đòn](docs/fx/attacks.gif) | **[Mười sáu đòn](skills/game-skill/references/effects.md).** Báo trước, tung ra, bay, trúng, tàn. Nhìn hình là biết lửa hay băng, kể cả khi bỏ màu. |
| ![Tung kỹ năng](docs/fx/skill.gif) | **[Tung kỹ năng](skills/game-skill/references/effects.md).** Bấm nút, vòng phép, cắt cảnh, ra đòn, số sát thương, rồi thanh máu tụt theo. |
| ![Hộp thoại](docs/fx/talk.gif) | **[Hộp thoại](skills/game-skill/references/effects.md).** Bong bóng nở ra từ người nói, chữ hiện dần và nghỉ ở dấu phẩy, lựa chọn hiện lần lượt. |
| ![Phần thưởng](docs/fx/popups.gif) | **[Phần thưởng](skills/game-skill/references/effects.md).** Số sát thương, lên cấp, nhặt đồ, đồng xu bay về ô đếm. |

## Dạy cả cách vẽ

Mọi hình dưới đây đều do mã trong repo này vẽ ra.

| | |
|---|---|
| ![Hành động](docs/actions.gif) | **[Hành động](skills/game-skill/references/action.md).** Mười ba hành động, mỗi tư thế khoảng hai chục con số. Một tư thế ra mọi hướng nhìn, mọi bộ đồ. |
| ![Chuyển động](docs/spacing.gif) | **[Chuyển động](skills/game-skill/references/animate.md).** Cùng một quãng đường, bốn cách đi. Chỉ khác nhịp mà ra cứng, êm, lanh hay nặng. |
| ![Sprite](docs/sprites.png) | **[Sprite](skills/game-skill/references/sprites.md).** Từ khớp xương tới nhân vật, năm hướng, các giai đoạn của cây, bốn bộ dạng từ một thân. |
| ![Bối cảnh](docs/parallax.gif) | **[Bối cảnh](skills/game-skill/references/scenes.md).** Sáu lớp chạy sáu tốc độ, càng xa càng mờ sương. |
| ![Không khí](docs/scenes.png) | **[Không khí](skills/game-skill/references/scenes.md).** Từng lớp riêng, rồi cùng một cảnh lúc ban ngày, hoàng hôn và đêm. |
| ![Khối và chất liệu](docs/draw2d.png) | **[Khối và chất liệu](skills/game-skill/references/draw2d.md).** Sáu bước từ bóng dáng tới có khối. Rồi đất, kim loại, kính, gỗ, rêu, nước. |
| ![3D](docs/draw3d.gif) | **[3D](skills/game-skill/references/draw3d.md).** Một góc nhỏ 3.006 tam giác chưa kể mặt biển, dựng và chiếu sáng bằng mã trong Godot. |
| ![3D, từng bước](docs/draw3d.png) | **[3D, từng bước](skills/game-skill/references/draw3d.md).** Khối, dáng, màu, ánh sáng, không khí. Rồi cùng cảnh đó về đêm, chỉ đổi ánh sáng. |

## Nhanh, có số đo

![Biểu đồ: mỗi hình một ảnh 26,4 ms, MultiMesh bằng GDScript 10,7, chung atlas 7,9, MultiMesh bằng Rust 4,4, chuyển động trong shader 4,2](docs/speed.svg)

Biểu đồ đo số mili giây mỗi khung khi vẽ 10.000 hình động, càng ngắn càng tốt. Gom hình vào chung một atlas đã được phần lớn lợi ích. MultiMesh ghi bằng GDScript, cách hay được khuyên, lại **chậm hơn** sprite thường. Bạn có thể tự chạy [phép đo](examples/godot-one-draw/README.md) trên máy mình.

## Cả một studio

![Sáu bàn làm việc với các trang của mình, và vòng quay lại từ đầu](docs/studio.vi.svg)

| Bàn | Trang | Làm xong thì có |
|---|---|---|
| **Chỉ đạo** | [tư duy làm game](skills/game-skill/references/think.md) · [chiến lược](skills/game-skill/references/strategy.md) · [ý tưởng](skills/game-skill/references/idea.md) · [vận hành studio](skills/game-skill/references/studio.md) | một trang ghi rõ làm game nào, lớn cỡ nào, khi nào dừng |
| **Thiết kế** | [màn chơi](skills/game-skill/references/levels.md) · [cân bằng](skills/game-skill/references/balance.md) · [cốt truyện](skills/game-skill/references/story.md) · [điều khiển](skills/game-skill/references/feel.md) | lựa chọn luôn đáng cân nhắc, có mô phỏng chứng minh |
| **Kỹ thuật** | [kiến trúc](skills/game-skill/references/code.md) · [bộ nhớ](skills/game-skill/references/memory.md) · [nhân vật AI](skills/game-skill/references/actors.md) · [nhiều người chơi](skills/game-skill/references/network.md) | luật chơi kiểm được, bộ nhớ được trả lại |
| **Mỹ thuật** | [18 phong cách](skills/game-skill/references/styles.md) · [phác thảo](skills/game-skill/references/sketch.md) · [vẽ bằng mã](skills/game-skill/references/draw.md) · [2D](skills/game-skill/references/draw2d.md) · [sprite](skills/game-skill/references/sprites.md) · [bối cảnh](skills/game-skill/references/scenes.md) · [3D](skills/game-skill/references/draw3d.md) · [mô hình 3D](skills/game-skill/references/models3d.md) · [hành động](skills/game-skill/references/action.md) · [hiệu ứng kỹ năng](skills/game-skill/references/effects.md) · [diễn hoạt](skills/game-skill/references/animate.md) · [đến và đi](skills/game-skill/references/motion.md) · [phân loại](skills/game-skill/references/assets.md) · [render](skills/game-skill/references/render.md) | một phong cách, nằm trong ngân sách khung hình |
| **Giao diện** | [màn hình, âm thanh](skills/game-skill/references/ui-audio.md) · [dễ tiếp cận, đa ngôn ngữ](skills/game-skill/references/access.md) | ai cũng đọc được và chơi được |
| **Phát hành** | [đánh giá](skills/game-skill/references/review.md) · [hậu kiểm](skills/game-skill/references/verify.md) · [nhiều phiên bản](skills/game-skill/references/builds.md) · [ra mắt](skills/game-skill/references/launch.md) · [sau phát hành](skills/game-skill/references/live.md) | bằng chứng, bản phát hành, và đường lui |
| **Tự học** | [cải tiến](skills/game-skill/references/evolve.md) | skill tốt hơn lúc đầu |

Tra khi cần: [Godot 4.8](skills/game-skill/references/godot-48.md) · [Rust trong Godot](skills/game-skill/references/gdext.md) · [wgpu 31, Bevy 0.20](skills/game-skill/references/rust-engines.md) · [xuất web](skills/game-skill/references/web.md)

**Ít tốn token.** [Trang điều hướng](skills/game-skill/SKILL.md) dưới 1.500 token. Mỗi trang còn lại dưới 1.800, chỉ mở khi tới giai đoạn đó. CI tự kiểm mức này.

## Một game, nhiều phiên bản

```bash
GODOT=/đường/dẫn/godot python3 tools/build.py examples/godot-builds --jobs 3
```

Web, Linux, máy cầm tay, Windows và bản demo cho Mac từ một dự án, mất 17 giây trên laptop. Mỗi bản có dung lượng, mã kiểm và commit. [Dự án mẫu](examples/godot-builds/README.md) còn có ba mức đồ hoạ và bài kiểm rò bộ nhớ để chép dùng.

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
| `actions` | vẽ sẵn một nhân vật: 13 hành động, 5 hướng |
| `look` | một ảnh ở dạng màu, xám, bóng đen và thu nhỏ |
| `style` | một bản vẽ ra 18 kiểu bề mặt, từ nét mực tới kính màu |
| `pack` | cắt viền các file PNG rồi gom vào atlas |
| `sheet` | xếp mọi PNG lên một trang |
| `audit` | tương phản, bảng màu, độ phủ bằng số |
| `mem` | bộ nhớ ảnh của cả thư mục, có mức trần |
| `diff` | báo lỗi khi hình đổi quá nhiều |

## Ảnh bìa

Khổ ngang, vuông và dọc, tiếng Anh và tiếng Việt, nằm trong [docs/covers](docs/covers). [Một lệnh](tools/covers.py) dàn trang từ chính các hình ở trên.

| | | |
|---|---|---|
| ![18 phong cách đồ họa game](docs/covers/looks.vi.jpg) | ![Game 3D bằng mã](docs/covers/3d.vi.jpg) | ![Kỹ năng có lực](docs/covers/effects.vi.jpg) |
| ![Hộp thoại có hồn](docs/covers/talk.vi.jpg) | ![Chuyển động có sức nặng](docs/covers/motion.vi.jpg) | ![Vẽ bằng mã](docs/covers/art.vi.jpg) |

## Đóng góp

Mỗi pull request một bài học, có bằng chứng. Đọc [cách skill tự học](skills/game-skill/references/evolve.md), rồi chạy:

```bash
python3 tools/test_check.py && python3 tools/test_build.py && python3 tools/check.py
```

[MIT](LICENSE) cho cả mã, chữ và hình. Tên và logo ceestudio.app không nằm trong giấy phép này.
