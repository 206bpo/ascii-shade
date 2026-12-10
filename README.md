<div align="center">

# ▓▒░ ascii-shade ░▒▓

**Turn any window on your desktop into live, full-color ASCII art.**

![Rust](https://img.shields.io/badge/rust-2024-orange?logo=rust)
![macroquad](https://img.shields.io/badge/rendering-macroquad-blueviolet)
![xcap](https://img.shields.io/badge/capture-xcap-informational)

![ascii-shade hero](docs/images/hero.png)

</div>

---

`ascii-shade` captures a window of your choice every frame, breaks it into a grid of cells, and redraws each cell as a single colored character, picked by brightness from a character ramp. Point it at a video, a game, or your terminal and watch it turn into text.

## ✨ Features

- 🎯 **Capture any window.** Choose from a list of every open window at startup.
- 🌈 **Full color.** Each character takes the average hue of the cell it replaces, normalized so even dark areas stay vivid.
- 🔠 **Brightness-mapped glyphs.** A 16-step ramp (` .,:;i1tfLCG08@#`) with a gamma curve that lifts the mid-tones.
- 📐 **Adjustable resolution.** You choose the cell size: small cells for detail, large ones for a chunky retro look.
- 🖥️ **Crisp, high-DPI text.** Rendered with an embedded JetBrains Mono font, so nothing has to sit next to the binary.

## 🖼️ Before & After

<table>
<tr>
<th>Before: the captured window</th>
<th>After: ascii-shade (cell size 16)</th>
</tr>
<tr>
<td><img src="docs/images/before.png" alt="original image"></td>
<td><img src="docs/images/after.png" alt="ascii rendered image"></td>
</tr>
</table>

## 📐 Cell Size

At startup you're asked for a **cell size**: the width and height, in pixels of the captured image, of the block that becomes one character. It's the main knob for the look of the output:

| Cell size | Look |
|:---:|---|
| **8** | Fine-grained. Shapes and gradients stay recognizable, and up close the characters blend into texture. |
| **16** *(default)* | The sweet spot. You can still read every character, and the image still holds together. |
| **32** | Big, chunky, poster-like. Every glyph is clearly visible. |

<details open>
<summary><b>cell size 8</b></summary>

![cell size 8](docs/images/cell-8.png)
</details>

<details>
<summary><b>cell size 16</b></summary>

![cell size 16](docs/images/cell-16.png)
</details>

<details open>
<summary><b>cell size 32</b></summary>

![cell size 32](docs/images/cell-32.png)
</details>

> 💡 Smaller cells mean more characters to draw each frame. If things get sluggish, raise the cell size or run with `--release`.

## 🚀 Getting Started

### Requirements

- [Rust](https://rustup.rs) (edition 2024, so Rust 1.85 or newer)
- **macOS:** grant screen-recording permission to your terminal under
  *System Settings → Privacy & Security → Screen & System Audio Recording*

### Run

```sh
git clone <this-repo>
cd ascii-shade
cargo run --release
```

### Usage

```text
Choose cell size (default is 16): 12      ← press Enter for the default
Possible windows:
0: Finder
1: Firefox — YouTube
2: Terminal
...
1                                          ← pick a window by number
```

A window opens and starts mirroring your selection as ASCII art in real time. Resize it freely, and the image scales to fit.

## ⚙️ How It Works

```text
 ┌──────────────┐   capture   ┌──────────────┐   per cell   ┌───────────────────┐
 │ target window│ ──────────▶ │  RGBA image  │ ───────────▶ │ avg luma + color  │
 └──────────────┘    (xcap)   └──────────────┘              └─────────┬─────────┘
                                                                      │ gamma 0.6
                                                                      ▼
                         ┌──────────────┐   draw_text_ex   ┌───────────────────┐
                         │ macroquad    │ ◀─────────────── │ ramp[luma] = glyph│
                         │ window       │                  └───────────────────┘
                         └──────────────┘
```

1. **Capture.** [`xcap`](https://crates.io/crates/xcap) grabs the selected window as an RGBA image.
2. **Sample.** The image is split into `cell × cell` blocks. For each block, the program computes the perceived brightness (`0.299 R + 0.587 G + 0.114 B`) and the average color.
3. **Shape.** The brightness goes through a gamma curve (`^0.6`) to brighten the mid-tones, then picks a glyph from the ramp. Dark cells become ` ` or `.`, bright cells become `@` or `#`.
4. **Color.** The average color is scaled so that its strongest channel hits 255. Brightness is already carried by the glyph, so the color only carries the hue.
5. **Draw.** [`macroquad`](https://crates.io/crates/macroquad) draws each glyph, scaled to fit the window.

## 🎨 Customizing

Everything lives in [`src/main.rs`](src/main.rs):

| What | Where | Try |
|---|---|---|
| Character ramp | `const RAMP` | `b" .oO0@"` for bubbles, `b" .-+xX#"` for a sketch look |
| Contrast | `.powf(0.6)` | lower → brighter, higher → moodier |
| Font | `assets/JetBrainsMono-Regular.ttf` | any monospace `.ttf` |
| Color | `Color::from_rgba(...)` | swap in `GREEN` for an old-school terminal look |

## 🛠️ Built With

- [macroquad](https://github.com/not-fl3/macroquad): rendering and windowing
- [xcap](https://github.com/nashaofu/xcap): cross-platform window capture
- [JetBrains Mono](https://www.jetbrains.com/lp/mono/): the font

---

<div align="center">
<sub>made with <code>@#%*+=-:.</code> and 🦀</sub>
</div>
