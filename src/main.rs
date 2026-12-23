//! ascii-shade: mirrors a desktop window as live, colored ASCII art.
//!
//! Structure:
//! - A background thread captures the selected window as fast as the render
//!   loop can consume frames and hands them over through a channel.
//! - The render loop (macroquad, on the main thread) takes the newest frame,
//!   splits it into square cells and draws one character per cell (see
//!   [`shader`]). The character is chosen by the cell's brightness, its color
//!   by the cell's hue. Characters are drawn from a pre-rendered glyph atlas
//!   (see [`atlas`]).
//! - [`capture`] is a work-in-progress ScreenCaptureKit backend, meant to
//!   replace `xcap` for faster capture. It is not used yet.
//!
//! Capture runs on its own thread because `capture_image` can take tens of
//! milliseconds; doing it inline would cap the frame rate at the capture speed.

mod atlas;
mod capture;
mod shader;

use atlas::GlyphAtlas;
use macroquad::prelude::*;
use shader::ScreenMapping;
use std::env;
use std::io;
use std::sync::mpsc::{Receiver, sync_channel};
use std::time::{Duration, Instant};
use xcap::Window;
use xcap::image::RgbaImage;

/// Embedded at compile time so the binary works from any directory.
const FONT_BYTES: &[u8] = include_bytes!("../assets/JetBrainsMono-Regular.ttf");

/// Cell size (in captured image pixels) used when the prompt is left empty.
const DEFAULT_CELL_SIZE: usize = 16;

/// A captured frame and how long capturing it took.
type CapturedFrame = (RgbaImage, Duration);

/// Window settings for macroquad: title, native high-DPI rendering and vsync.
fn window_conf() -> Conf {
    Conf {
        window_title: String::from("ascii-shade"),
        // Render at the display's native resolution. Without this, macOS
        // renders at half resolution on Retina screens and upscales, which
        // makes small glyphs blurry.
        high_dpi: true,
        platform: miniquad::conf::Platform {
            // Sync to the display refresh rate (one frame per vblank).
            swap_interval: Some(1),
            ..Default::default()
        },
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let draw_color = parse_args();

    // Setup is read from the terminal. The macroquad window is already open at
    // this point and will appear unresponsive until both prompts are answered.
    let cell_size = read_cell_size();
    let window = select_window();

    let font = load_ttf_font_from_bytes(FONT_BYTES).unwrap();
    let rx = spawn_capture_thread(window);

    // Block for the first frame so `image` is always initialized. This must
    // come after the thread is spawned, otherwise nothing could ever send.
    let (mut image, mut t_capture) = rx.recv().expect("Capture thread Stopped");

    // Built on the first frame and rebuilt whenever the on-screen cell size
    // or the DPI scale changes (window resized or moved to another display),
    // so glyphs are always drawn 1:1 in physical pixels.
    let mut atlas: Option<GlyphAtlas> = None;

    loop {
        // Non-blocking: use a new frame if one arrived, otherwise redraw the
        // last one. This keeps the render loop independent of capture speed.
        if let Ok((img, t)) = rx.try_recv() {
            image = img;
            t_capture = t;
        }
        let mapping = ScreenMapping::fit_to_screen(image.width(), image.height());

        // Cell size in screen points, used as the font size. A size of 0
        // would draw nothing, hence the lower bound.
        let font_size = ((cell_size as f32 * mapping.scale).round() as u16).max(1);
        let dpi = screen_dpi_scale();
        if atlas
            .as_ref()
            .is_none_or(|a| a.font_size() != font_size || a.dpi() != dpi)
        {
            atlas = Some(GlyphAtlas::new(shader::RAMP, &font, font_size, dpi));
        }
        let atlas = atlas.as_ref().unwrap();

        clear_background(BLACK);
        let i_render = Instant::now();
        shader::render(&image, cell_size, mapping, draw_color, atlas);
        let t_render = i_render.elapsed();
        println!(
            "Time to capture: {:?} Time to render: {:?} FPS: {}",
            t_capture,
            t_render,
            get_fps()
        );
        next_frame().await;
    }
}

/// Reads the command line. Returns whether cells are drawn in color: they are
/// unless `-c` is given. Other arguments are ignored; more than one panics.
fn parse_args() -> bool {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() > 1 {
        panic!("too many arguments!");
    }
    !args.iter().any(|arg| arg == "-c")
}

/// Asks for the cell size on the terminal. Empty input picks the default.
fn read_cell_size() -> usize {
    let mut input = String::new();
    println!("Choose cell size (default is {DEFAULT_CELL_SIZE}): ");
    io::stdin()
        .read_line(&mut input)
        .expect("could not read input");
    let cell_size = match input.trim() {
        "" => DEFAULT_CELL_SIZE,
        s => s.parse().expect("could not parse cell size"),
    };
    if cell_size < 2 {
        panic!("cell size must be at least 2");
    }
    cell_size
}

/// Lists all open windows and lets the user pick one by index.
fn select_window() -> Window {
    let mut windows = Window::all().unwrap();

    println!("Possible windows: ");
    for (i, window) in windows.iter().enumerate() {
        println!("{}: {}", i, window.title().unwrap());
    }
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("unable to read input");
    let index: usize = input.trim().parse().expect("input not a number");
    if index >= windows.len() {
        panic!("No valid window Picked");
    }
    windows.swap_remove(index)
}

/// Starts capturing `window` on a background thread and returns the receiving
/// end of the frame channel. The thread stops once the receiver is dropped.
fn spawn_capture_thread(window: Window) -> Receiver<CapturedFrame> {
    // Capacity 1: the capture thread can be at most one frame ahead of the
    // renderer, so the displayed frame is never more than one capture old and
    // the thread does not burn CPU on frames that would be thrown away.
    let (tx, rx) = sync_channel(1);

    std::thread::spawn(move || {
        loop {
            let t = Instant::now();
            let result = window.capture_image();
            let t_capture = t.elapsed();
            match result {
                Ok(img) => {
                    if tx.send((img, t_capture)).is_err() {
                        break;
                    }
                }
                Err(e) => eprintln!("capture failed: {e}"),
            }
        }
    });

    rx
}
