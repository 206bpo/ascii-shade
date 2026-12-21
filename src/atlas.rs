//! Pre-rendered glyphs, so a frame can draw all cells from one texture.

use macroquad::prelude::*;

/// Every character of a ramp rendered into one texture, side by side:
/// character `i` occupies the square `i * glyph_tex .. (i + 1) * glyph_tex`
/// (texture pixels). Glyphs are white on a transparent background, so they
/// can be tinted when drawn.
///
/// Because all glyphs live in one texture, every cell draws from the same
/// texture and macroquad can batch the draws.
///
/// The texture has physical-pixel resolution. macroquad measures screen
/// coordinates in points, and on a high-DPI display one point is `dpi`
/// physical pixels; `draw_text_ex` already rasterizes at `font_size * dpi`.
/// An atlas built in points would lose that resolution and look blurry.
pub struct GlyphAtlas {
    /// The whole render target, not just its texture: dropping the last
    /// `RenderTarget` handle deletes its render pass, and with it the texture.
    target: RenderTarget,
    /// Font size in points the atlas was built for.
    font_size: u16,
    /// DPI scale the atlas was built for.
    dpi: f32,
    /// Side length of one glyph square in texture (physical) pixels.
    glyph_tex: u32,
}

impl GlyphAtlas {
    /// Renders `ramp` at `font_size` points for a display with DPI scale
    /// `dpi`.
    ///
    /// `set_camera` and `set_default_camera` flush pending draws, so the
    /// atlas is complete when this returns.
    pub fn new(ramp: &[u8], font: &Font, font_size: u16, dpi: f32) -> Self {
        // Same rounding as `draw_text_ex` uses for its rasterization size.
        let glyph_tex = (font_size as f32 * dpi).ceil() as u32;
        let target = render_target(ramp.len() as u32 * glyph_tex, glyph_tex);
        // Keep pixel edges hard; glyphs are drawn 1:1 anyway.
        target.texture.set_filter(FilterMode::Nearest);

        // World units are points, like on screen: the target is `w` x `h`
        // points, so text drawn at `font_size` fills exactly as many texture
        // pixels as it would screen pixels. A positive y zoom makes the
        // texture come out upright when drawn with `draw_texture_ex`; the
        // negative zoom of `Camera2D::from_display_rect` would store it upside
        // down.
        let g = glyph_tex as f32 / dpi;
        let (w, h) = (ramp.len() as f32 * g, g);
        set_camera(&Camera2D {
            target: vec2(w / 2.0, h / 2.0),
            zoom: vec2(2.0 / w, 2.0 / h),
            render_target: Some(target.clone()),
            ..Default::default()
        });
        // Must come after `set_camera`, otherwise it clears the window instead.
        clear_background(BLANK);

        // One baseline for all glyphs, so they line up (a '.' stays at the
        // bottom instead of being centered): center the ramp's combined extent
        // (tallest ascender to deepest descender) vertically in the cell.
        let all = std::str::from_utf8(ramp).expect("ramp must be valid UTF-8");
        let all_dims = measure_text(all, Some(font), font_size, 1.0);
        let baseline = snap_to_pixels((g - all_dims.height) / 2.0 + all_dims.offset_y, dpi);

        let mut buf = [0u8; 4];
        for (i, &c) in ramp.iter().enumerate() {
            let text: &str = (c as char).encode_utf8(&mut buf);
            let dims = measure_text(text, Some(font), font_size, 1.0);
            draw_text_ex(
                text,
                // Centered horizontally in the glyph's square.
                snap_to_pixels(i as f32 * g + (g - dims.width) / 2.0, dpi),
                baseline,
                TextParams {
                    font: Some(font),
                    font_size,
                    color: WHITE,
                    ..Default::default()
                },
            );
        }

        // Without this, all later drawing would also go into this target.
        set_default_camera();
        GlyphAtlas {
            target,
            font_size,
            dpi,
            glyph_tex,
        }
    }

    /// Font size in points the atlas was built for.
    pub fn font_size(&self) -> u16 {
        self.font_size
    }

    /// DPI scale the atlas was built for.
    pub fn dpi(&self) -> f32 {
        self.dpi
    }

    /// Side length of one glyph square in physical pixels.
    pub fn glyph_px(&self) -> f32 {
        self.glyph_tex as f32
    }

    /// Draws glyph `index` with its top-left corner at `(x, y)` (screen
    /// points), tinted with `color`. Only the left `width_px` physical pixels
    /// of the glyph are drawn, so it can be cut to a narrower cell; pass
    /// [`glyph_px`](Self::glyph_px) for the whole glyph.
    pub fn draw(&self, index: usize, x: f32, y: f32, width_px: f32, color: Color) {
        let glyph_px = self.glyph_px();
        draw_texture_ex(
            &self.target.texture,
            // Whole physical pixels, so glyph pixels map 1:1 to screen pixels
            // and stay sharp.
            snap_to_pixels(x, self.dpi),
            snap_to_pixels(y, self.dpi),
            color,
            DrawTextureParams {
                dest_size: Some(vec2(width_px / self.dpi, glyph_px / self.dpi)),
                // The source rect is in texture (physical) pixels.
                source: Some(Rect::new(index as f32 * glyph_px, 0.0, width_px, glyph_px)),
                ..Default::default()
            },
        );
    }
}

/// Snaps a coordinate in points to whole physical pixels.
fn snap_to_pixels(v: f32, dpi: f32) -> f32 {
    (v * dpi).round() / dpi
}
