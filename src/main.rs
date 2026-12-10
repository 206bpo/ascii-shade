use macroquad::prelude::*;
use std::io::{self, Write};
use std::time::{Duration, Instant};
use xcap::{
    Window, XCapError,
    image::{ImageBuffer, Rgba},
};

fn window_conf() -> Conf {
    Conf {
        window_title: String::from("ascii-shade"),
        // window_width: 1000,
        // window_height: 1000,
        // window_resizable: false,
        high_dpi: true,
        platform: miniquad::conf::Platform {
            // swap_interval: Some(24),
            ..Default::default()
        },
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    const MAX_ERROR_COUNT: usize = 5;
    let mut retry_count: usize = 0;
    let mut cell_buff: String = String::new();
    print!("Choose cell size (default is 16): ");
    io::stdout().flush().expect("could not flush stdout");
    io::stdin()
        .read_line(&mut cell_buff)
        .expect("could not read input");
    let cell_size: usize = match cell_buff.trim() {
        "" => 16,
        s => s.parse().expect("could not parse cell size"),
    };
    if cell_size < 2 {
        panic!("cell size must be at least 2");
    }

    let window = select_window();

    let (tx, rx) = std::sync::mpsc::sync_channel(1);

    std::thread::spawn(move || {
        loop {
            match window.capture_image() {
                Ok(img) => {
                    // blocks until the render loop took the previous frame
                    if tx.send(img).is_err() {
                        break; // render side closed -> stop
                    }
                }
                Err(e) => eprintln!("capture failed: {e}"),
            }
        }
    });
    // wait for the first frame (after spawning, or this blocks forever)
    let mut image: ImageBuffer<Rgba<u8>, Vec<u8>> = rx.recv().expect("Capture thread Stopped");

    let font =
        load_ttf_font_from_bytes(include_bytes!("../assets/JetBrainsMono-Regular.ttf")).unwrap();
    let mut i_render: Instant;
    let mut t_render: Duration;

    loop {
        clear_background(BLACK);
        // swap in a newer frame if one has arrived, otherwise redraw the old one
        if let Ok(img) = rx.try_recv() {
            image = img;
        }
        let (img_w, img_h) = image.dimensions();
        let (x0, y0, w, _h) = fit_to_screen(img_w as f32, img_h as f32);
        let scale = w / img_w as f32;
        i_render = Instant::now();
        apply_shader_and_render(
            img_w as usize,
            img_h as usize,
            &image,
            cell_size,
            x0,
            y0,
            scale,
            &font,
        );
        t_render = i_render.elapsed();
        println!("Time to render: {:?} FPS: {}", t_render, get_fps());
        next_frame().await;
    }
}

fn apply_shader_and_render(
    width: usize,
    height: usize,
    bytes: &[u8],
    cell: usize,
    x0: f32,
    y0: f32,
    scale: f32,
    font: &Font,
) {
    let mut buf = [0u8; 4];
    let stride = width * 4;
    let mut cell_w: usize;
    let mut cell_h: usize;
    for cell_y in (0..height).step_by(cell) {
        for cell_x in (0..width).step_by(cell) {
            cell_w = cell.min(width - cell_x);
            cell_h = cell.min(height - cell_y);

            let (mut r_sum, mut g_sum, mut b_sum): (u32, u32, u32) = (0, 0, 0);
            for y in cell_y..cell_y + cell_h {
                for x in cell_x..cell_x + cell_w {
                    let i = y * stride + x * 4;
                    let (r, g, b) = (bytes[i] as u32, bytes[i + 1] as u32, bytes[i + 2] as u32);
                    r_sum += r;
                    g_sum += g;
                    b_sum += b;
                }
            }
            let n = (cell_w * cell_h) as u32;
            let (r, g, b) = (r_sum / n, g_sum / n, b_sum / n);
            let avg = (299 * r + 587 * g + 114 * b) / 1000;
            let avg = ((avg as f32 / 255.0).powf(0.6) * 255.0) as u8; // <1 brightens mids
            let curr_char: char = char_for(avg);
            let m = r.max(g).max(b).max(1);
            let col = Color::from_rgba(
                (r * 255 / m) as u8,
                (g * 255 / m) as u8,
                (b * 255 / m) as u8,
                255,
            );
            draw_text_ex(
                curr_char.encode_utf8(&mut buf),
                x0 + cell_x as f32 * scale,
                y0 + (cell_y + cell_h) as f32 * scale,
                TextParams {
                    font: Some(font),
                    font_size: ((cell as f32 * scale).round() as u16).max(1),
                    font_scale: 1.0,
                    color: col,
                    ..Default::default()
                },
            );
        }
    }
}

const RAMP: &[u8] = b" .,:;i1tfLCG08@#";
fn char_for(brightness: u8) -> char {
    RAMP[brightness as usize * (RAMP.len() - 1) / 255] as char
}

fn select_window() -> Window {
    let windows = Window::all().unwrap();
    let mut open_windows: Vec<(String, Window)> = Vec::new();

    println!("Possible windows: ");
    for (i, window) in windows.into_iter().enumerate() {
        open_windows.push((window.title().unwrap(), window.clone()));
        println!("{}: {}", i, window.title().unwrap());
    }
    let mut input: String = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("unable to read input");
    let index: usize = input.trim().parse().expect("input not a number");
    if index >= open_windows.len() {
        panic!("No valid window Picked");
    }
    open_windows.get(index).unwrap().1.clone()
}

fn fit_to_screen(img_w: f32, img_h: f32) -> (f32, f32, f32, f32) {
    let (sw, sh) = (screen_width(), screen_height());
    let scale = (sw / img_w).min(sh / img_h);
    let (w, h) = (img_w * scale, img_h * scale);
    ((sw - w) / 2.0, (sh - h) / 2.0, w, h)
}

fn handle_image_capture_error(error: XCapError) {
    eprintln!("Fatal Error, can not recover:\n{error:#}");
    panic!();
}
