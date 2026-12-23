<div align="center">

# ▓▒░ ascii-shade ░▒▓

**Turn any window on your desktop into live, full-color ASCII art.**

![Rust](https://img.shields.io/badge/rust-2024-orange?logo=rust)
![macroquad](https://img.shields.io/badge/rendering-macroquad-blueviolet)
![xcap](https://img.shields.io/badge/capture-xcap-informational)
![macOS](https://img.shields.io/badge/platform-macOS%2012.3%2B-lightgrey?logo=apple)

![ascii-shade hero](docs/images/hero.png)

</div>

---

`ascii-shade` captures a window of your choice every frame, breaks it into a grid of cells, and redraws each cell as a single colored character, picked by brightness from a character ramp. Point it at a video, a game, or your terminal and watch it turn into text.

## ✨ Features

- 🎯 **Capture any window.** Choose from a list of every open window at startup.
- 🌈 **Full color.** Each character takes the average hue of the cell it replaces, normalized so even dark areas stay vivid. Prefer classic white-on-black? Pass `-c`.
- 🔠 **Brightness-mapped glyphs.** A 16-step ramp (` .,:;i1tfLCG08@#`) with a gamma curve that lifts the mid-tones.
- 📐 **Adjustable resolution.** You choose the cell size: small cells for detail, large ones for a chunky retro look.
- 🖥️ **Crisp, high-DPI text.** Glyphs are pre-rendered at your display's physical resolution and drawn pixel-for-pixel. The JetBrains Mono font is embedded, so nothing has to sit next to the binary.
- ⚡ **Fast.** All glyphs come from a single texture atlas, so a whole frame is drawn in a few batched draw calls, and capture runs on its own thread so a slow capture never stalls rendering.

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

> 💡 Smaller cells mean more characters to draw each frame. If things get sluggish, raise the cell size or run with `--release`. (Dependencies are already optimized in debug builds, see `[profile.dev.package.'*']` in `Cargo.toml`.)

## 🚀 Getting Started

### Requirements

- [Rust](https://rustup.rs) 1.88 or newer (edition 2024, and the code uses `slice::as_chunks`)
- **macOS 12.3 or newer.** The project depends on the [`screencapturekit`](https://crates.io/crates/screencapturekit) crate, which only builds on macOS.
- **Xcode** (the full app, not only the Command Line Tools), with its license accepted. `screencapturekit` compiles a small Swift bridge and looks for Swift's libraries inside Xcode. One-time setup:
  ```sh
  sudo xcode-select -s /Applications/Xcode.app
  sudo xcodebuild -license accept
  sudo xcodebuild -runFirstLaunch
  ```
- **Screen-recording permission** for your terminal under
  *System Settings → Privacy & Security → Screen & System Audio Recording*

<details>
<summary><b>Build fails with <code>linking with `cc` failed</code>?</b></summary>

- **Exit status 69:** the Xcode license hasn't been accepted yet. Run `sudo xcodebuild -license accept`.
- **`Undefined symbols … swiftCompatibility56`:** the Swift libraries weren't found. Check that `xcode-select -p` points at Xcode, then run `cargo clean -p screencapturekit` and build again.
- **Only have the Command Line Tools?** Point the linker at their Swift libraries instead, in `.cargo/config.toml`:
  ```toml
  [target.aarch64-apple-darwin]
  rustflags = ["-L", "native=/Library/Developer/CommandLineTools/usr/lib/swift/macosx"]
  ```
</details>

### Run

```sh
git clone <this-repo>
cd ascii-shade
cargo run --release            # full color
cargo run --release -- -c      # monochrome: white characters only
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

A window opens and starts mirroring your selection as ASCII art in real time. Resize it freely, and the image scales to fit. The ascii-shade window already opens before the prompts; it stays blank until you've answered both.

While it runs, the terminal prints a line per frame with the capture time, the render time and the frame rate:

```text
Time to capture: 18.2ms Time to render: 1.1ms FPS: 60
```

## ⚙️ How It Works

```text
 capture thread                       render loop (main thread, every frame)
 ──────────────                       ─────────────────────────────────────
 ┌──────────────┐  newest   ┌──────────────┐   per cell   ┌───────────────────┐
 │ xcap: target │  frame    │  RGBA image  │ ───────────▶ │ avg luma + color  │
 │ window       │ ────────▶ │              │              └─────────┬─────────┘
 └──────────────┘ (channel) └──────────────┘                        │ gamma 0.6
                                                                    ▼
                         ┌──────────────┐  draw_texture_ex ┌───────────────────┐
                         │ macroquad    │ ◀─────────────── │ glyph atlas[luma] │
                         │ window       │                  └───────────────────┘
                         └──────────────┘
```

1. **Capture.** A background thread uses [`xcap`](https://crates.io/crates/xcap) to grab the selected window as an RGBA image, as fast as the renderer consumes frames. A channel with room for one frame hands it over, so the picture is never more than one capture old. If no new frame has arrived, the last one is drawn again.
2. **Sample.** The image is split into `cell × cell` blocks. For each block, the program computes the average color and its perceived brightness (`0.299 R + 0.587 G + 0.114 B`).
3. **Shape.** The brightness goes through a gamma curve (`^0.6`) to brighten the mid-tones, then picks a glyph from the ramp. Dark cells become ` ` or `.`, bright cells become `@` or `#`. Spaces are skipped entirely.
4. **Color.** The average color is scaled so that its strongest channel hits 255. Brightness is already carried by the glyph, so the color only carries the hue. With `-c`, every glyph is white.
5. **Draw.** On the first frame, every ramp character is rendered once into a **glyph atlas**: a single texture at the display's physical resolution. Each cell then draws its glyph from that texture with [`macroquad`](https://crates.io/crates/macroquad), tinted with the cell's color and snapped to whole pixels. Because every cell uses the same texture, macroquad batches them into a few draw calls. The atlas is rebuilt when the cell's on-screen size or the display's DPI changes (resizing, moving to another monitor).

## 🗂️ Project Layout

| File | What it does |
|---|---|
| [`src/main.rs`](src/main.rs) | Command line and terminal prompts, window selection, the capture thread and the render loop |
| [`src/shader.rs`](src/shader.rs) | Turns the image into cells: averaging, brightness, glyph choice, color, and fitting the image to the window |
| [`src/atlas.rs`](src/atlas.rs) | The glyph atlas: renders the ramp into one texture and draws single glyphs from it |
| [`src/capture.rs`](src/capture.rs) | 🚧 Work in progress: capture through Apple's ScreenCaptureKit, meant to replace `xcap` for faster capture. Not used yet. |

## 🎨 Customizing

| What | Where | Try |
|---|---|---|
| Character ramp | `RAMP` in [`src/shader.rs`](src/shader.rs) (the first character must stay a space) | `b" .oO0@"` for bubbles, `b" .-+xX#"` for a sketch look |
| Contrast | `.powf(0.6)` in `brightness` in [`src/shader.rs`](src/shader.rs) | lower → brighter, higher → moodier |
| Color | `hue_color` and `WHITE` in `render` in [`src/shader.rs`](src/shader.rs) | swap in `GREEN` for an old-school terminal look |
| Font | `FONT_BYTES` in [`src/main.rs`](src/main.rs), files in `assets/` | any monospace `.ttf` |
| Default cell size | `DEFAULT_CELL_SIZE` in [`src/main.rs`](src/main.rs) | `8` for detail, `32` for chunky |

## 🛠️ Built With

- [macroquad](https://github.com/not-fl3/macroquad): rendering and windowing
- [xcap](https://github.com/nashaofu/xcap): window capture
- [screencapturekit](https://github.com/doom-fish/screencapturekit-rs): Rust bindings for Apple's ScreenCaptureKit (work in progress)
- [JetBrains Mono](https://www.jetbrains.com/lp/mono/): the font

---

<div align="center">
<sub>made with <code>@#%*+=-:.</code> and 🦀</sub>
</div>
