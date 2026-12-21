//! Turns a captured image into ASCII cells and draws them.

use crate::atlas::GlyphAtlas;
use macroquad::prelude::*;
use xcap::image::RgbaImage;

/// Characters ordered from least to most ink, i.e. dark to bright. The first
/// one must be the space: [`render`] skips index 0.
pub const RAMP: &[u8] = b" .,:;i1tfLCG08@#";

/// Maps image coordinates to screen coordinates (points): a pixel at `(x, y)`
/// in the image lands at `(x0 + x * scale, y0 + y * scale)` on screen.
#[derive(Clone, Copy)]
pub struct ScreenMapping {
    pub x0: f32,
    pub y0: f32,
    /// Screen points per image pixel. Usually below 1, because captures on
    /// Retina displays are in physical pixels.
    pub scale: f32,
}

impl ScreenMapping {
    /// Scales an image to fit the window while keeping its aspect ratio,
    /// centered.
    pub fn fit_to_screen(img_w: u32, img_h: u32) -> Self {
        let (img_w, img_h) = (img_w as f32, img_h as f32);
        let (sw, sh) = (screen_width(), screen_height());
        let scale = (sw / img_w).min(sh / img_h);
        let (w, h) = (img_w * scale, img_h * scale);
        ScreenMapping {
            x0: (sw - w) / 2.0,
            y0: (sh - h) / 2.0,
            scale,
        }
    }
}

/// Splits `image` into square cells of `cell` image pixels and draws one
/// glyph per cell, chosen by the cell's brightness. With `draw_color`, the
/// glyph is tinted with the cell's hue, otherwise it is white.
pub fn render(
    image: &RgbaImage,
    cell: usize,
    mapping: ScreenMapping,
    draw_color: bool,
    atlas: &GlyphAtlas,
) {
    let (width, height) = (image.width() as usize, image.height() as usize);
    for cell_y in (0..height).step_by(cell) {
        for cell_x in (0..width).step_by(cell) {
            // Cells on the right and bottom edges can be smaller than `cell`.
            let cell_w = cell.min(width - cell_x);
            let cell_h = cell.min(height - cell_y);

            let (r, g, b) = average_color(image.as_raw(), width, cell_x, cell_y, cell_w, cell_h);
            let glyph = glyph_index(brightness(r, g, b));
            // Index 0 is the space: invisible, so skipping it saves many draw
            // calls in dark scenes.
            if glyph == 0 {
                continue;
            }

            let color = if draw_color {
                hue_color(r, g, b)
            } else {
                WHITE
            };

            // Cells on the right edge can be narrower than a glyph; cut the
            // glyph to the cell instead of letting it spill past the image.
            // (Bottom-edge cells would only lose empty space below the
            // baseline, so they are drawn full height.)
            let width_px = (cell_w as f32 * mapping.scale * atlas.dpi())
                .round()
                .min(atlas.glyph_px());
            if width_px < 1.0 {
                continue;
            }
            atlas.draw(
                glyph,
                mapping.x0 + cell_x as f32 * mapping.scale,
                mapping.y0 + cell_y as f32 * mapping.scale,
                width_px,
                color,
            );
        }
    }
}

/// Average red, green and blue (0..=255) of a `w` x `h` cell whose top-left
/// pixel is `(x, y)`, in an RGBA image `width` pixels wide. Alpha is ignored.
fn average_color(
    bytes: &[u8],
    width: usize,
    x: usize,
    y: usize,
    w: usize,
    h: usize,
) -> (u32, u32, u32) {
    // Each row is sliced once and split into 4-byte pixel arrays, which lets
    // the compiler drop per-pixel bounds checks and vectorize the loop.
    let stride = width * 4;
    let (mut r_sum, mut g_sum, mut b_sum): (u32, u32, u32) = (0, 0, 0);
    for row_y in y..y + h {
        let start = row_y * stride + x * 4;
        let (pixels, _) = bytes[start..start + w * 4].as_chunks::<4>();
        for px in pixels {
            r_sum += px[0] as u32;
            g_sum += px[1] as u32;
            b_sum += px[2] as u32;
        }
    }
    let n = (w * h) as u32;
    (r_sum / n, g_sum / n, b_sum / n)
}

/// Perceived brightness (0..=255) of a color, used to pick the glyph.
fn brightness(r: u32, g: u32, b: u32) -> u8 {
    // Rec. 601 luma. Luma is linear, so taking it from the averaged color
    // equals averaging it per pixel.
    let luma = (299 * r + 587 * g + 114 * b) / 1000;
    // Gamma < 1 brightens mid-tones; most screen content would otherwise only
    // use the lower part of the ramp.
    ((luma as f32 / 255.0).powf(0.6) * 255.0) as u8
}

/// Index into `RAMP` (and the glyph atlas) for a brightness.
fn glyph_index(brightness: u8) -> usize {
    brightness as usize * (RAMP.len() - 1) / 255
}

/// The color's hue at full intensity: scaled until the strongest channel is
/// 255. Brightness is already expressed by the glyph, so the color only
/// carries the hue; otherwise dark cells would be dark glyphs on a black
/// background.
fn hue_color(r: u32, g: u32, b: u32) -> Color {
    // `.max(1)` avoids dividing by zero for pure black.
    let m = r.max(g).max(b).max(1);
    Color::from_rgba(
        (r * 255 / m) as u8,
        (g * 255 / m) as u8,
        (b * 255 / m) as u8,
        255,
    )
}
