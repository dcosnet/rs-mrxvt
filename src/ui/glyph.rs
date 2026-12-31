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
//! ## Fonts
//!
//! `ui.font` names an installed family or a file; without it DejaVu Sans Mono
//! is used, or else any fixed-width font. Bold and italic come from the
//! family's own files where it has them. Characters the font lacks are looked
//! for in the other installed fonts (see [`super::fonts`]).
//!
//! ## Status
//!
//! Compiles only with `--features gpu`. The cache itself is testable
//! without a GPU; only the wgpu upload step needs graphics.

use std::collections::HashMap;
use std::path::Path;

use ab_glyph::{Font, FontVec, Glyph, PxScale, ScaleFont};
use anyhow::{self, Context};

use super::fonts::{self, FontInfo};

/// Font size when none is set.
pub const DEFAULT_FONT_SIZE: f32 = 14.0;

/// Sizes in pixels that follow from the font and its size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metrics {
    pub cell_width: u32,
    pub cell_height: u32,
    /// Distance of the text baseline from the top of the cell.
    pub baseline: f32,
    /// Rows of the underline and of the strikethrough: first, and one past
    /// the last.
    pub underline: (u32, u32),
    pub strikeout: (u32, u32),
}

impl Metrics {
    /// `size` is the font's height from ascent to descent.
    fn new(font: &FontVec, size: f32) -> Self {
        let scaled = font.as_scaled(PxScale::from(size));
        let cell_height = (size * 8.0 / 7.0).round().max(4.0) as u32;
        let baseline = (scaled.ascent() + (cell_height as f32 - size) / 2.0).ceil().min(cell_height as f32 - 1.0);
        let thick = (size / DEFAULT_FONT_SIZE).round().max(1.0) as u32;
        let up = (size * 4.0 / DEFAULT_FONT_SIZE).round() as u32;
        let line = |from: u32| {
            let from = from.min(cell_height.saturating_sub(thick));
            (from, from + thick)
        };
        Self {
            cell_width: scaled.h_advance(font.glyph_id('0')).ceil().max(2.0) as u32,
            cell_height,
            baseline,
            underline: line(baseline as u32 + thick),
            strikeout: line((baseline as u32).saturating_sub(up)),
        }
    }
}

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
    /// The family's plain, bold, italic and bold italic faces.
    faces: [Option<FontVec>; 4],
    /// `ui.font` and the pixel size in use.
    font: String,
    size: f32,
    metrics: Metrics,
    /// Installed fonts by preference; read when a character is missing.
    installed: Option<Vec<FontInfo>>,
    /// Those of them in use.
    fallback: Vec<(FontInfo, FontVec)>,
    /// (char, bold, italic) → CachedGlyph
    cache: HashMap<(char, bool, bool), CachedGlyph>,
    /// Braille as dots, not as blocks (`ui.braille`).
    braille_dots: bool,
}

impl GlyphCache {
    /// Build a new cache with the default font at the given pixel size.
    pub fn new(pixel_size: f32) -> anyhow::Result<Self> {
        let faces = load_family("")?;
        let metrics = Metrics::new(plain(&faces), pixel_size);
        Ok(Self {
            faces,
            font: String::new(),
            size: pixel_size,
            metrics,
            installed: None,
            fallback: Vec::new(),
            cache: HashMap::new(),
            braille_dots: false,
        })
    }

    /// Cell size and line positions for the current font.
    pub fn metrics(&self) -> Metrics {
        self.metrics
    }

    /// Follow the `ui.font` setting and the pixel size. Returns whether
    /// anything changed, in which case all glyphs are out of date.
    pub fn set_font(&mut self, font: &str, size: f32) -> bool {
        if font == self.font && size == self.size {
            return false;
        }
        if font != self.font {
            match load_family(font) {
                Ok(faces) => self.faces = faces,
                Err(e) => log::warn!("ui.font: {e}; keeping the font in use"),
            }
            self.font = font.to_owned();
        }
        self.size = size;
        self.metrics = Metrics::new(plain(&self.faces), size);
        self.cache.clear();
        true
    }

    /// The installed font to take `c` from, as an index into `fallback`.
    fn fallback_for(&mut self, c: char) -> Option<usize> {
        if let Some(i) = self.fallback.iter().position(|(_, f)| f.glyph_id(c).0 != 0 && f.outline(f.glyph_id(c)).is_some()) {
            return Some(i);
        }
        let installed = self.installed.get_or_insert_with(|| {
            let start = std::time::Instant::now();
            let fonts = fonts::by_preference(fonts::scan_all());
            log::info!("{} installed fonts read in {:?}", fonts.len(), start.elapsed());
            fonts
        });
        let info = installed.iter().find(|f| fonts::has_outline(f, c))?.clone();
        let font = load(&info).ok()?;
        log::info!("{c:?} comes from {}", info.path.display());
        self.fallback.push((info, font));
        Some(self.fallback.len() - 1)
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

    fn rasterize(&mut self, c: char, bold: bool, italic: bool) -> CachedGlyph {
        let m = self.metrics;
        let (cw, ch) = (m.cell_width as usize, m.cell_height as usize);
        let dots = if self.braille_dots { super::boxdraw::braille_dots(c, cw, ch) } else { None };
        if let Some(mask) = dots.or_else(|| super::boxdraw::draw(c, cw, ch)) {
            return CachedGlyph {
                width: cw,
                height: ch,
                pixels: mask.into_iter().flat_map(|a| [255, 255, 255, a]).collect(),
                bearing_x: 0.0,
                bearing_y: -m.baseline,
                advance: cw as f32,
            };
        }
        // The family's face for the style, or its plain one made bold or
        // italic here, or another installed font.
        let has = |f: &FontVec| f.glyph_id(c).0 != 0;
        let styled = |b: bool, i: bool| self.faces[usize::from(b) + 2 * usize::from(i)].as_ref().filter(|f| has(f));
        let own = [(bold, italic), (bold, false), (false, italic), (false, false)]
            .into_iter()
            .find(|&(b, i)| styled(b, i).is_some());
        let other = if own.is_none() { self.fallback_for(c) } else { None };
        let (font, has_bold, has_italic) = match (own, other) {
            (Some((b, i)), _) => (self.faces[usize::from(b) + 2 * usize::from(i)].as_ref().unwrap_or(plain(&self.faces)), b, i),
            (_, Some(n)) => (&self.fallback[n].1, false, false),
            // Nobody has it: the font's empty box.
            _ => (plain(&self.faces), false, false),
        };
        let (fake_bold, fake_italic) = (bold && !has_bold, italic && !has_italic);

        // The same size of letters as the plain face, and no wider than the
        // cells the character takes.
        let em = |f: &FontVec| f.height_unscaled() / f.units_per_em().unwrap_or(1000.0);
        let main = plain(&self.faces);
        let mut scale = PxScale::from(self.size / em(main) * em(font));
        let cells = unicode_width::UnicodeWidthChar::width(c).unwrap_or(1).clamp(1, 2);
        let room = (cw * cells) as f32;
        let glyph_id = font.glyph_id(c);
        let advance = font.as_scaled(scale).h_advance(glyph_id);
        if advance > room {
            scale = PxScale::from(scale.y * room / advance);
        }
        let scaled = font.as_scaled(scale);
        let advance = scaled.h_advance(glyph_id);
        // Other fonts have other widths: put theirs in the middle.
        let shift = if other.is_some() { ((room - advance) / 2.0).max(0.0) } else { 0.0 };
        let ascent = scaled.ascent();
        let glyph: Glyph = glyph_id.with_scale_and_position(scale, ab_glyph::point(shift, ascent));

        // Empty placeholder glyph if the outline is missing (rare).
        let Some(outlined) = font.outline_glyph(glyph) else {
            return CachedGlyph { width: 0, height: 0, pixels: Vec::new(), bearing_x: 0.0, bearing_y: 0.0, advance };
        };
        let bounds = outlined.px_bounds();
        // Made bold: drawn twice, one pixel apart. Made italic: the rows above
        // the baseline lean to the right.
        let lean = |y: usize| {
            if fake_italic { ((ascent - bounds.min.y - y as f32) * 0.2).round().max(0.0) as usize } else { 0 }
        };
        let width = bounds.width().max(1.0) as usize + lean(0) + usize::from(fake_bold);
        let height = bounds.height().max(1.0) as usize;

        let mut pixels = vec![0u8; width * height * 4];
        outlined.draw(|x, y, coverage| {
            let y = y as usize;
            for x in x as usize + lean(y)..=x as usize + lean(y) + usize::from(fake_bold) {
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
        self.size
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

/// The plain face, which is always there.
fn plain(faces: &[Option<FontVec>; 4]) -> &FontVec {
    faces[0].as_ref().expect("load_family fills the first face")
}

fn load(info: &FontInfo) -> anyhow::Result<FontVec> {
    let data = std::fs::read(&info.path).with_context(|| info.path.display().to_string())?;
    FontVec::try_from_vec_and_index(data, info.index)
        .map_err(|e| anyhow::anyhow!("{}: {e}", info.path.display()))
}

/// Usual places of DejaVu Sans Mono, to start without reading all fonts.
const DEJAVU: [&str; 5] = [
    "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    "/usr/share/fonts/dejavu/DejaVuSansMono.ttf",
    "/usr/share/fonts/dejavu-sans-mono/DejaVuSansMono.ttf",
    "/usr/local/share/fonts/dejavu/DejaVuSansMono.ttf",
];

/// Plain, bold, italic and bold italic faces of a family name or font file;
/// "" stands for the default. The first is always there.
fn load_family(font: &str) -> anyhow::Result<[Option<FontVec>; 4]> {
    let font = font.trim();
    let file = |p: &Path| fonts::faces(p).into_iter().next();
    // Bold and italic lie next to the plain file.
    let beside = |plain: &FontInfo| {
        let mut all = Vec::new();
        fonts::scan(plain.path.parent().unwrap_or(Path::new("/")), 0, &mut all);
        all
    };
    let (plain, all) = if font.is_empty() {
        match DEJAVU.iter().find_map(|p| file(Path::new(p))) {
            Some(f) => { let all = beside(&f); (f, all) }
            None => {
                let all = fonts::scan_all();
                let f = fonts::find(&all, "DejaVu Sans Mono", false, false).cloned()
                    .or_else(|| fonts::by_preference(all.clone()).into_iter().find(|f| f.monospaced))
                    .ok_or_else(|| anyhow::anyhow!("no fixed-width font is installed; install the DejaVu fonts"))?;
                (f, all)
            }
        }
    } else if font.contains('/') {
        let path = shellexpand::tilde(font);
        let f = file(Path::new(path.as_ref())).ok_or_else(|| anyhow::anyhow!("{font} is no font file that can be read"))?;
        let all = beside(&f);
        (f, all)
    } else {
        let all = fonts::scan_all();
        let f = fonts::find(&all, font, false, false).cloned()
            .ok_or_else(|| anyhow::anyhow!("no installed font is called {font:?}"))?;
        (f, all)
    };
    let mut faces = [Some(load(&plain)?), None, None, None];
    for (bold, italic) in [(true, false), (false, true), (true, true)] {
        faces[usize::from(bold) + 2 * usize::from(italic)] = plain.families.iter()
            .find_map(|n| fonts::find(&all, n, bold, italic))
            .filter(|f| f.italic == italic && (f.weight >= 600) == bold && (f.monospaced || !plain.monospaced))
            .and_then(|f| load(f).ok());
    }
    Ok(faces)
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

    fn ink(g: &CachedGlyph) -> u32 {
        g.pixels.chunks(4).map(|p| p[3] as u32).sum()
    }

    #[test]
    fn bold_and_italic_differ_from_plain() {
        let Ok(mut cache) = GlyphCache::new(13.0) else { return };
        // With the family's own faces, and made from the plain one.
        for real in [true, false] {
            if !real {
                cache.faces[1..].fill_with(|| None);
                cache.clear();
            }
            let plain = cache.get('l', false, false).clone();
            assert!(ink(cache.get('l', true, false)) > ink(&plain), "real: {real}");
            assert_ne!(cache.get('l', false, true).pixels, plain.pixels, "real: {real}");
        }
    }

    #[test]
    fn the_default_size_keeps_its_cell() {
        let Ok(cache) = GlyphCache::new(DEFAULT_FONT_SIZE) else { return };
        if !DEJAVU.iter().any(|p| Path::new(p).exists()) { return }
        let m = cache.metrics();
        assert_eq!((m.cell_width, m.cell_height, m.baseline), (8, 16, 13.0));
        assert_eq!((m.underline, m.strikeout), ((14, 15), (9, 10)));
    }

    #[test]
    fn every_size_fits_its_cell() {
        let Ok(mut cache) = GlyphCache::new(DEFAULT_FONT_SIZE) else { return };
        for size in 6..=144 {
            cache.set_font("", size as f32);
            let m = cache.metrics();
            assert!(m.underline.1 <= m.cell_height && m.strikeout.1 < m.underline.1, "{size}: {m:?}");
            for c in ['M', 'g', '|', '\u{2588}', '@'] {
                let g = cache.get(c, false, false);
                assert!(g.width as u32 <= m.cell_width + 1, "{size} {c}: {} in {m:?}", g.width);
                assert!(m.baseline + g.bearing_y + g.height as f32 <= m.cell_height as f32 + 1.0, "{size} {c}");
            }
        }
    }

    #[test]
    fn a_font_that_is_not_there_changes_nothing() {
        let Ok(mut cache) = GlyphCache::new(DEFAULT_FONT_SIZE) else { return };
        let before = cache.get('a', false, false).pixels.clone();
        cache.set_font("No Such Font 123", DEFAULT_FONT_SIZE);
        assert_eq!(cache.get('a', false, false).pixels, before);
        cache.set_font("/etc/hostname", DEFAULT_FONT_SIZE);
        assert_eq!(cache.get('a', false, false).pixels, before);
        assert!(!cache.set_font("/etc/hostname", DEFAULT_FONT_SIZE), "tried once");
    }

    #[test]
    fn missing_characters_come_from_other_fonts() {
        let Ok(mut cache) = GlyphCache::new(DEFAULT_FONT_SIZE) else { return };
        let all = fonts::by_preference(fonts::scan_all());
        for c in ['\u{4e2d}', '\u{ac00}', '\u{2801}', '\u{1d400}'] {
            // Braille is drawn here; the font itself comes first.
            let ours = c == '\u{2801}' || plain(&cache.faces).glyph_id(c).0 != 0;
            let there = !ours && all.iter().any(|f| fonts::has_outline(f, c));
            let g = cache.get(c, false, false).clone();
            let m = cache.metrics();
            assert!(g.width as u32 <= 2 * m.cell_width + 1);
            assert_eq!(cache.fallback.iter().any(|(_, f)| f.glyph_id(c).0 != 0), there, "{c}");
        }
        // One font in use must not answer for the next with its empty box.
        for c in ['\u{4e2d}', '\u{5d0}', '\u{e01}', '\u{939}'] {
            if let Some(i) = cache.fallback_for(c) {
                assert_ne!(cache.fallback[i].1.glyph_id(c).0, 0, "{c}");
            }
        }
        // One nobody has is looked for once and shows as a box.
        assert!(cache.get('\u{e5a5}', false, false).width > 0 || cache.fallback_for('\u{e5a5}').is_some());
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
