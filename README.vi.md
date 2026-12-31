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

<p align="center">
<img src="docs/ai/claude-code.svg" width="36" alt="Claude Code" title="Claude Code">
<img src="docs/ai/codex.svg" width="36" alt="Codex" title="Codex">
<img src="docs/ai/cursor.svg" width="36" alt="Cursor" title="Cursor">
<img src="docs/ai/antigravity.svg" width="36" alt="Antigravity" title="Antigravity">
<img src="docs/ai/gemini.svg" width="36" alt="Gemini CLI" title="Gemini CLI">
<img src="docs/ai/copilot.svg" width="36" alt="GitHub Copilot" title="GitHub Copilot">
<img src="docs/ai/windsurf.svg" width="36" alt="Windsurf" title="Windsurf">
<img src="docs/ai/opencode.svg" width="36" alt="OpenCode" title="OpenCode">
<img src="docs/ai/grok.svg" width="36" alt="Grok Build" title="Grok Build">
<img src="docs/ai/qwen.svg" width="36" alt="Qwen Code" title="Qwen Code">
<img src="docs/ai/kimi.svg" width="36" alt="Kimi Code" title="Kimi Code">
<img src="docs/ai/trae.svg" width="36" alt="Trae" title="Trae">
<img src="docs/ai/cline.svg" width="36" alt="Cline" title="Cline">
<img src="docs/ai/zed.svg" width="36" alt="Zed" title="Zed">
<img src="docs/ai/warp.svg" width="36" alt="Warp" title="Warp">
<img src="docs/ai/chatgpt.svg" width="36" alt="ChatGPT" title="ChatGPT">
<img src="docs/ai/claude.svg" width="36" alt="Claude" title="Claude">
<img src="docs/ai/deepseek.svg" width="36" alt="DeepSeek" title="DeepSeek">
<img src="docs/ai/mistral.svg" width="36" alt="Mistral" title="Mistral">
<img src="docs/ai/perplexity.svg" width="36" alt="Perplexity" title="Perplexity">
</p>

Chép một dòng, dán vào cửa sổ lệnh, xong. Máy cần có [Node.js](https://nodejs.org) 22.20 trở lên.

**Cài cho tất cả một lượt**

```bash
npx -y skills add -a claude-code codex antigravity trae -g -y tranbaocuongutm/game-skill
```

**Hoặc chỉ cài cho AI bạn dùng**

<table>
<tr>
<td width="50%">

<img src="docs/ai/claude-code.svg" width="28" align="absmiddle" alt=""> <b>Claude Code</b> · Rồi gõ <code>/game-skill</code>

```bash
npx -y skills add -a claude-code -g -y tranbaocuongutm/game-skill
```

</td>
<td width="50%">

<img src="docs/ai/codex.svg" width="28" align="absmiddle" alt=""> <b>Codex</b> · Rồi gõ <code>$game-skill</code>

```bash
npx -y skills add -a codex -g -y tranbaocuongutm/game-skill
```

</td>
</tr>
<tr>
<td width="50%">

<img src="docs/ai/cursor.svg" width="28" align="absmiddle" alt=""> <b>Cursor</b> · Rồi nói “Dùng game-skill”

```bash
npx -y skills add -a cursor -g -y tranbaocuongutm/game-skill
```

</td>
<td width="50%">

<img src="docs/ai/antigravity.svg" width="28" align="absmiddle" alt=""> <b>Antigravity</b> · Rồi gõ <code>/game-skill</code>

```bash
npx -y skills add -a antigravity antigravity-cli -g -y tranbaocuongutm/game-skill
```

</td>
</tr>
<tr>
<td width="50%">

<img src="docs/ai/gemini.svg" width="28" align="absmiddle" alt=""> <b>Gemini CLI</b> · Rồi nói “Dùng game-skill”

```bash
npx -y skills add -a gemini-cli -g -y tranbaocuongutm/game-skill
```

</td>
<td width="50%">

<img src="docs/ai/copilot.svg" width="28" align="absmiddle" alt=""> <b>GitHub Copilot</b> · Rồi nói “Dùng game-skill”

```bash
npx -y skills add -a github-copilot -g -y tranbaocuongutm/game-skill
```

</td>
</tr>
<tr>
<td width="50%">

<img src="docs/ai/windsurf.svg" width="28" align="absmiddle" alt=""> <b>Windsurf</b> · Rồi nói “Dùng game-skill”

```bash
npx -y skills add -a windsurf -g -y tranbaocuongutm/game-skill
```

</td>
<td width="50%">

<img src="docs/ai/opencode.svg" width="28" align="absmiddle" alt=""> <b>OpenCode</b> · Rồi gõ <code>@game-skill</code>

```bash
npx -y skills add -a opencode -g -y tranbaocuongutm/game-skill
```

</td>
</tr>
<tr>
<td width="50%">

<img src="docs/ai/grok.svg" width="28" align="absmiddle" alt=""> <b>Grok Build</b> · Rồi nói “Dùng game-skill”

```bash
npx -y skills add -a grok -g -y tranbaocuongutm/game-skill
```

</td>
<td width="50%">

<img src="docs/ai/qwen.svg" width="28" align="absmiddle" alt=""> <b>Qwen Code</b> · Rồi nói “Dùng game-skill”

```bash
npx -y skills add -a qwen-code -g -y tranbaocuongutm/game-skill
```

</td>
</tr>
<tr>
<td width="50%">

<img src="docs/ai/kimi.svg" width="28" align="absmiddle" alt=""> <b>Kimi Code</b> · Rồi nói “Dùng game-skill”

```bash
npx -y skills add -a kimi-code-cli -g -y tranbaocuongutm/game-skill
```

</td>
<td width="50%">

<img src="docs/ai/trae.svg" width="28" align="absmiddle" alt=""> <b>Trae</b> · Rồi nói “Dùng game-skill”

```bash
npx -y skills add -a trae -g -y tranbaocuongutm/game-skill
```

</td>
</tr>
</table>

Còn hơn 60 AI khác cũng dùng dòng này, như <code>cline</code>, <code>roo</code>, <code>kilo</code>, <code>goose</code>, <code>amp</code>, <code>warp</code>, <code>zed</code>, <code>junie</code>: đổi tên sau <code>-a</code>. [Danh sách tên](https://github.com/vercel-labs/skills/blob/main/docs/agents.md). Bỏ <code>-g</code> nếu chỉ muốn cài trong dự án đang mở.

Rồi nhờ AI, ví dụ:

> Dùng game-skill. Cảnh 2D của tôi bị giật khi có 3.000 hình.

> Dùng game-skill. Cho tôi ba ý tưởng game câu cá nhỏ, rồi phác thảo ý hay nhất.

### Không cần cài: ChatGPT, Claude, Gemini và các AI chat khác

Dán đoạn này, đổi dòng cuối thành việc của bạn:

```text
Đọc https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/skills/game-skill/SKILL.md rồi làm theo.
Các trang con nằm ở https://raw.githubusercontent.com/tranbaocuongutm/game-skill/main/skills/game-skill/references/ cộng với tên tệp. Chỉ mở trang cần dùng.
Việc của tôi: cho ba ý tưởng game câu cá nhỏ, rồi phác thảo ý hay nhất.
```

**AI không mở được đường dẫn?** Đính kèm [game-skill.md](https://github.com/tranbaocuongutm/game-skill/raw/main/dist/game-skill.md), mọi trang gom trong một tệp. Tệp này khoảng 31.000 token, nên đường dẫn mở được thì cứ dùng đường dẫn.

**Dùng app Claude hoặc claude.ai?** Tải [game-skill.zip](https://github.com/tranbaocuongutm/game-skill/raw/main/dist/game-skill.zip) lên làm skill, cuộc trò chuyện nào cũng dùng được.

<details>
<summary><b>Cập nhật, gỡ, hoặc cài khi không có Node.js</b></summary>

Cập nhật:

```bash
npx -y skills update game-skill -g -y
```

Gỡ:

```bash
npx -y skills remove game-skill -g -y
```

Không có Node.js, trên macOS hoặc Linux:

```bash
git clone --depth 1 https://github.com/tranbaocuongutm/game-skill && mkdir -p ~/.agents/skills ~/.claude/skills && cp -r game-skill/skills/game-skill ~/.agents/skills/ && cp -r game-skill/skills/game-skill ~/.claude/skills/
```

</details>

<sub>Công cụ cài là <a href="https://github.com/vercel-labs/skills">skills</a>, mã mở của Vercel. Nó gửi số liệu sử dụng ẩn danh; thêm <code>DISABLE_TELEMETRY=1</code> vào trước dòng lệnh để tắt. Tên và logo các AI thuộc về chủ của chúng, đặt ở đây chỉ để cho biết skill dùng được với AI nào.</sub>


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
python3 tools/test_check.py && python3 tools/test_build.py && python3 tools/pack.py --check && python3 tools/check.py
```

[MIT](LICENSE) cho cả mã, chữ và hình. Tên và logo ceestudio.app không nằm trong giấy phép này.
