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

//! Installed fonts, found by reading the font files themselves: no X server
//! font list and no fontconfig, so it is the same on X11, on Wayland and in
//! a bare container.

use std::fs::File;
use std::path::{Path, PathBuf};

use memmap2::Mmap;
use ttf_parser::{name_id, Face};

/// One face of an installed font file.
#[derive(Debug, Clone, PartialEq)]
pub struct FontInfo {
    pub path: PathBuf,
    /// Position in a collection (.ttc), else 0.
    pub index: u32,
    /// "DejaVu Sans Mono"; some fonts have two names.
    pub families: Vec<String>,
    pub weight: u16,
    pub italic: bool,
    pub monospaced: bool,
}

/// Where fonts are installed, the user's own first.
pub fn font_dirs() -> Vec<PathBuf> {
    let var = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let mut dirs = Vec::new();
    if let Some(home) = var("HOME").map(PathBuf::from) {
        let data = var("XDG_DATA_HOME").map_or_else(|| home.join(".local/share"), PathBuf::from);
        dirs.push(data.join("fonts"));
        dirs.push(home.join(".fonts"));
    }
    let data = var("XDG_DATA_DIRS").unwrap_or_default();
    for d in data.split(':').filter(|d| d.starts_with('/')).chain(["/usr/local/share", "/usr/share"]) {
        let d = Path::new(d).join("fonts");
        if !dirs.contains(&d) {
            dirs.push(d);
        }
    }
    dirs
}

/// All outline fonts in `dir`, and `depth` levels of directories below it.
pub fn scan(dir: &Path, depth: u32, found: &mut Vec<FontInfo>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            if depth > 0 {
                scan(&path, depth - 1, found);
            }
        } else {
            found.extend(faces(&path));
        }
    }
}

/// Every installed font.
pub fn scan_all() -> Vec<FontInfo> {
    let mut found = Vec::new();
    for dir in font_dirs() {
        scan(&dir, 8, &mut found);
    }
    found
}

/// The faces in one file; empty when it is no outline font.
pub fn faces(path: &Path) -> Vec<FontInfo> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if !matches!(ext.as_str(), "ttf" | "otf" | "ttc" | "otc") {
        return Vec::new();
    }
    let Some(data) = map(path) else { return Vec::new() };
    let count = ttf_parser::fonts_in_collection(&data).unwrap_or(1).min(256);
    (0..count).filter_map(|index| {
        let face = Face::parse(&data, index).ok()?;
        let mut families: Vec<String> = Vec::new();
        for n in face.names() {
            if matches!(n.name_id, name_id::FAMILY | name_id::TYPOGRAPHIC_FAMILY) {
                if let Some(s) = n.to_string().filter(|s| !families.contains(s)) {
                    families.push(s);
                }
            }
        }
        Some(FontInfo {
            path: path.to_owned(),
            index,
            families,
            weight: face.weight().to_number(),
            italic: face.is_italic() || face.is_oblique(),
            monospaced: face.is_monospaced(),
        })
    }).collect()
}

/// Only the parts that are looked at get read from disk.
fn map(path: &Path) -> Option<Mmap> {
    let file = File::open(path).ok().filter(|f| f.metadata().is_ok_and(|m| m.is_file()))?;
    // SAFETY: opened read-only. Package managers replace font files by
    // renaming; the mapping keeps the old one.
    unsafe { Mmap::map(&file) }.ok()
}

/// The face of `family` nearest to the wanted style.
pub fn find<'a>(fonts: &'a [FontInfo], family: &str, bold: bool, italic: bool) -> Option<&'a FontInfo> {
    let weight = if bold { 700 } else { 400 };
    fonts.iter()
        .filter(|f| f.families.iter().any(|n| n.eq_ignore_ascii_case(family)))
        .min_by_key(|f| (f.italic != italic, f.weight.abs_diff(weight)))
}

/// `fonts` in the order in which to look for a character the terminal's own
/// font lacks: upright and of normal weight, fixed width first, and Unifont,
/// which has nearly everything but is coarse, last.
pub fn by_preference(mut fonts: Vec<FontInfo>) -> Vec<FontInfo> {
    let is = |f: &FontInfo, s: &str| f.families.iter().any(|n| n.contains(s));
    fonts.retain(|f| !is(f, "LastResort") && !is(f, "Last Resort") && !is(f, "Adobe Blank"));
    fonts.sort_by_key(|f| {
        let rank = if is(f, "Unifont") {
            4
        } else if f.monospaced || is(f, " Mono") {
            0
        } else if is(f, "Symbols") || is(f, "DejaVu Sans") {
            1
        } else if is(f, "Noto Sans") {
            2
        } else {
            3
        };
        (f.italic, f.weight.abs_diff(400) > 100, rank, f.weight.abs_diff(400))
    });
    fonts
}

/// Whether the face has an outline for `c`. Color emoji fonts hold pictures
/// instead, which we cannot draw.
pub fn has_outline(font: &FontInfo, c: char) -> bool {
    map(&font.path).is_some_and(|data| {
        Face::parse(&data, font.index).is_ok_and(|face| {
            face.glyph_index(c).is_some_and(|g| face.glyph_bounding_box(g).is_some())
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn font(family: &str, weight: u16, italic: bool, monospaced: bool) -> FontInfo {
        FontInfo { path: family.into(), index: 0, families: vec![family.into()], weight, italic, monospaced }
    }

    #[test]
    fn the_nearest_style_is_found() {
        let fonts = [font("A Mono", 400, false, true), font("A Mono", 600, false, true),
            font("A Mono", 400, true, true), font("B", 700, true, false)];
        assert_eq!(find(&fonts, "a mono", false, false), Some(&fonts[0]));
        assert_eq!(find(&fonts, "A Mono", true, false), Some(&fonts[1]));
        assert_eq!(find(&fonts, "A Mono", true, true), Some(&fonts[2]));
        assert_eq!(find(&fonts, "C", false, false), None);
    }

    #[test]
    fn fallback_order() {
        let sorted = by_preference(vec![font("Unifont", 400, false, true), font("Fancy", 400, false, false),
            font("X Mono", 400, true, true), font("X Mono", 400, false, true), font("LastResort", 400, false, false)]);
        let names: Vec<_> = sorted.iter().map(|f| (f.families[0].as_str(), f.italic)).collect();
        assert_eq!(names, [("X Mono", false), ("Fancy", false), ("Unifont", false), ("X Mono", true)]);
    }

    #[test]
    fn other_files_are_no_fonts() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["a.ttf", "b.ttc", "c.txt", "d.otf"] {
            std::fs::write(dir.path().join(name), b"no font at all").unwrap();
        }
        std::fs::write(dir.path().join("empty.ttf"), b"").unwrap();
        std::os::unix::fs::symlink(dir.path(), dir.path().join("loop")).unwrap();
        let mut found = Vec::new();
        scan(dir.path(), 8, &mut found);
        assert!(found.is_empty());
    }
}
