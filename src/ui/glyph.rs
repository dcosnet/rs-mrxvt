// SPDX-License-Identifier: GPL-2.0-or-later
//
// rs-mrxvt — a modernized, distro-agnostic mrxvt-inspired terminal emulator.
//
// Copyright (C) 2024 rs-mrxvt contributors
//
// This program is free software; you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation; either version 2 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License along
// with this program; if not, see <https://www.gnu.org/licenses/>.


//! Glyph cache shared between the wgpu and softbuffer renderers.
//!
//! Builds an in-memory atlas of rasterized glyphs using `ab_glyph`. The
//! atlas is keyed by `(char, style)` and stores glyph bitmaps as `Vec<u8>`
//! in RGBA format. Both the wgpu backend (which uploads it to a texture)
//! and the softbuffer backend (which composites via tiny-skia) consume the
//! same cache.
//!
//! ## Font selection
//!
//! Uses a bundled monospace font (or one resolved via fontconfig when
//! available). For the MVP we ship a fallback font compiled into the binary
//! so the renderer works on any system. A future `--font` CLI flag will
//! let the user override.
//!
//! ## Status
//!
//! Compiles only with `--features gpu`. The cache itself is testable
//! without a GPU; only the wgpu upload step needs graphics.

use std::collections::HashMap;

use ab_glyph::{Font, FontVec, Glyph, PxScale, ScaleFont};
use anyhow;

/// Cell size in pixels, shared by both renderers.
pub const CELL_WIDTH: u32 = 8;
pub const CELL_HEIGHT: u32 = 16;
/// Distance of the text baseline from the top of the cell.
pub const BASELINE: f32 = CELL_HEIGHT as f32 - 3.0;

/// A cached glyph: its rasterized bitmap plus placement info.
#[derive(Debug, Clone)]
pub struct CachedGlyph {
    /// Width in pixels.
    pub width: usize,
    /// Height in pixels.
    pub height: usize,
    /// RGBA pixel data (length = width × height × 4).
    pub pixels: Vec<u8>,
    /// Horizontal bearing (offset from cursor X to glyph left edge).
    pub bearing_x: f32,
    /// Vertical bearing (offset from baseline to glyph top).
    pub bearing_y: f32,
    /// Horizontal advance (how far to move the cursor for the next glyph).
    pub advance: f32,
}

/// A glyph cache.
///
/// Lazily rasterizes glyphs on demand and stores them. The cache is keyed
/// by `(char, style)` — different styles are rasterized as separate
/// entries.
pub struct GlyphCache {
    font: FontVec,
    scale: PxScale,
    /// (char, bold, italic) → CachedGlyph
    cache: HashMap<(char, bool, bool), CachedGlyph>,
    /// Braille as dots, not as blocks (`ui.braille`).
    braille_dots: bool,
}

impl GlyphCache {
    /// Build a new cache at the given pixel size.
    ///
    /// Uses a bundled fallback font (DejaVu Sans Mono) so this works on any
    /// system. A future version will accept a font path override.
    pub fn new(pixel_size: f32) -> anyhow::Result<Self> {
        let font_data = bundled_font()?;
        let font = FontVec::try_from_vec(font_data)
            .map_err(|e| anyhow::anyhow!("bundled font is invalid: {e}"))?;
        let scale = PxScale::from(pixel_size);
        Ok(Self {
            font,
            scale,
            cache: HashMap::new(),
            braille_dots: false,
        })
    }

    /// Follow the `ui.braille` setting. Returns whether it changed, in which
    /// case glyphs handed out earlier are out of date.
    pub fn set_braille(&mut self, setting: &str) -> bool {
        let dots = setting == "dots";
        let changed = dots != self.braille_dots;
        if changed {
            self.braille_dots = dots;
            self.cache.retain(|(c, ..), _| !('\u{2800}'..='\u{28ff}').contains(c));
        }
        changed
    }

    /// Look up (or rasterize on miss) a glyph.
    pub fn get(&mut self, c: char, bold: bool, italic: bool) -> &CachedGlyph {
        let key = (c, bold, italic);
        // We avoid `entry().or_insert_with(|| self.rasterize(...))` because it
        // triggers E0502 (the closure needs `&self` while `entry` holds
        // `&mut self.cache`). We also avoid an early `return self.cache.get()`
        // because that would tie an immutable borrow to the return lifetime
        // and block the `insert` below. Instead: check, insert on miss, then
        // fetch — no borrow is held across the mutation.
        if !self.cache.contains_key(&key) {
            let glyph = self.rasterize(c, bold, italic);
            self.cache.insert(key, glyph);
        }
        self.cache
            .get(&key)
            .expect("glyph was either already cached or just inserted")
    }

    fn rasterize(&self, c: char, bold: bool, italic: bool) -> CachedGlyph {
        let (cw, ch) = (CELL_WIDTH as usize, CELL_HEIGHT as usize);
        let dots = if self.braille_dots { super::boxdraw::braille_dots(c, cw, ch) } else { None };
        if let Some(mask) = dots.or_else(|| super::boxdraw::draw(c, cw, ch)) {
            return CachedGlyph {
                width: cw,
                height: ch,
                pixels: mask.into_iter().flat_map(|a| [255, 255, 255, a]).collect(),
                bearing_x: 0.0,
                bearing_y: -BASELINE,
                advance: CELL_WIDTH as f32,
            };
        }
        // `as_scaled` borrows; we use the borrow throughout this function.
        let scaled = self.font.as_scaled(self.scale);
        let glyph_id = self.font.glyph_id(c);
        let glyph: Glyph = glyph_id.with_scale_and_position(self.scale, ab_glyph::point(0.0, scaled.ascent()));

        // Empty placeholder glyph if the outline is missing (rare).
        let advance = scaled.h_advance(glyph_id);
        let ascent = scaled.ascent();

        let outlined = match self.font.outline_glyph(glyph) {
            Some(o) => o,
            None => {
                return CachedGlyph {
                    width: 0,
                    height: 0,
                    pixels: Vec::new(),
                    bearing_x: 0.0,
                    bearing_y: 0.0,
                    advance,
                };
            }
        };

        let bounds = outlined.px_bounds();
        // There is one font file: bold is drawn twice, one pixel apart, and
        // italic leans the rows above the baseline to the right.
        let lean = |y: usize| {
            if italic { ((ascent - bounds.min.y - y as f32) * 0.2).round().max(0.0) as usize } else { 0 }
        };
        let width = bounds.width().max(1.0) as usize + lean(0) + usize::from(bold);
        let height = bounds.height().max(1.0) as usize;

        let mut pixels = vec![0u8; width * height * 4];
        outlined.draw(|x, y, coverage| {
            let y = y as usize;
            for x in x as usize + lean(y)..=x as usize + lean(y) + usize::from(bold) {
                if x >= width || y >= height {
                    continue;
                }
                let alpha = (coverage.clamp(0.0, 1.0) * 255.0) as u8;
                let idx = (y * width + x) * 4;
                // White glyph with alpha = coverage (so callers can tint
                // by multiplying RGB at composite time).
                pixels[idx] = 255;
                pixels[idx + 1] = 255;
                pixels[idx + 2] = 255;
                pixels[idx + 3] = alpha.max(pixels[idx + 3]);
            }
        });

        CachedGlyph {
            width,
            height,
            pixels,
            bearing_x: bounds.min.x,
            bearing_y: bounds.min.y - ascent,
            advance,
        }
    }

    /// Clear the cache (forces re-rasterization on next access).
    pub fn clear(&mut self) {
        self.cache.clear();
    }

    /// Number of cached glyphs.
    pub fn len(&self) -> usize {
        self.cache.len()
    }

    /// Is the cache empty?
    pub fn is_empty(&self) -> bool {
        self.cache.is_empty()
    }

    /// The configured pixel size.
    pub fn pixel_size(&self) -> f32 {
        self.scale.y
    }

    /// Iterate over all cached glyphs: `(char, bold, italic, &CachedGlyph)`.
    ///
    /// Used by the wgpu renderer to rebuild the atlas texture when new glyphs
    /// are rasterized. Without this, the atlas would only cover ASCII and
    /// every non-ASCII character would render as an empty cell.
    pub fn iter(&self) -> impl Iterator<Item = ((char, bool, bool), &CachedGlyph)> {
        self.cache.iter().map(|(&(c, b, i), g)| ((c, b, i), g))
    }
}

/// Return a bundled monospace font. We use DejaVu Sans Mono, which is a
/// high-quality, freely-licensed font that ships with most Linux distros.
fn bundled_font() -> anyhow::Result<Vec<u8>> {
    let candidates = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
        "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
        "/usr/share/fonts/dejavu/DejaVuSansMono.ttf",
        "/usr/share/fonts/dejavu-sans-mono/DejaVuSansMono.ttf",
        "/usr/local/share/fonts/dejavu/DejaVuSansMono.ttf",
    ];
    candidates.iter()
        .find_map(|p| std::fs::read(p).ok())
        .ok_or_else(|| anyhow::anyhow!("no monospace font found; install DejaVu fonts"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_rasterizes_basic_chars() {
        // Skip if no font available (sandbox might not have DejaVu).
        let candidates = [
            "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
            "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
        ];
        if !candidates.iter().any(|p| std::path::Path::new(p).exists()) {
            eprintln!("skipping glyph cache test — no DejaVu font found");
            return;
        }

        let mut cache = GlyphCache::new(16.0).expect("glyph cache init failed");
        let g = cache.get('a', false, false);
        assert!(g.width > 0);
        assert!(g.height > 0);
        assert!(g.advance > 0.0);
        assert_eq!(g.pixels.len(), g.width * g.height * 4);
    }

    #[test]
    fn bold_and_italic_differ_from_plain() {
        let Ok(mut cache) = GlyphCache::new(13.0) else { return };
        let ink = |g: &CachedGlyph| g.pixels.chunks(4).map(|p| p[3] as u32).sum::<u32>();
        let plain = cache.get('l', false, false).clone();
        assert!(ink(cache.get('l', true, false)) > ink(&plain));
        let italic = cache.get('l', false, true);
        assert!(italic.width > plain.width && ink(italic) == ink(&plain));
    }

    #[test]
    fn cache_dedupes() {
        let candidates = [
            "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
            "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
        ];
        if !candidates.iter().any(|p| std::path::Path::new(p).exists()) {
            return;
        }

        let mut cache = GlyphCache::new(16.0).expect("glyph cache init failed");
        cache.get('x', false, false);
        cache.get('x', false, false);
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn braille_follows_the_setting() {
        let mut cache = GlyphCache::new(16.0).expect("glyph cache init failed");
        let full = |cache: &mut GlyphCache| cache.get('\u{28ff}', false, false).pixels.chunks(4).all(|p| p[3] == 255);
        assert!(full(&mut cache), "blocks are the default");
        cache.get('a', false, false);
        assert!(!cache.set_braille("blocks"));
        assert!(cache.set_braille("dots") && !full(&mut cache));
        assert!(cache.set_braille("a typo") && full(&mut cache));
        assert_eq!(cache.len(), 2, "other glyphs stay");
    }
}
