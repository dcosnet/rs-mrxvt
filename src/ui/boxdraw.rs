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


//! Block and line characters, drawn to fill the cell: U+2500 to U+259F, the
//! corner triangles, braille (U+2800 to U+28FF), and the sixths, eighths, slopes and shades newer art
//! uses (U+1FB00 to U+1FB9F, U+1CD00 to U+1CDE5).
//!
//! A font draws them for its own line height. In our fixed cell that leaves
//! gaps between rows, which breaks up ANSI art, frames and progress bars.

/// Lines leaving the centre of U+2500..=U+257F: one hex digit each for up,
/// right, down and left; 1 light, 2 heavy, 3 double. 0: left to the font
/// (dashes and diagonals).
#[rustfmt::skip]
const LINES: [u16; 128] = [
    0x0101, 0x0202, 0x1010, 0x2020, 0, 0, 0, 0,
    0, 0, 0, 0, 0x0110, 0x0210, 0x0120, 0x0220,
    0x0011, 0x0012, 0x0021, 0x0022, 0x1100, 0x1200, 0x2100, 0x2200,
    0x1001, 0x1002, 0x2001, 0x2002, 0x1110, 0x1210, 0x2110, 0x1120,
    0x2120, 0x2210, 0x1220, 0x2220, 0x1011, 0x1012, 0x2011, 0x1021,
    0x2021, 0x2012, 0x1022, 0x2022, 0x0111, 0x0112, 0x0211, 0x0212,
    0x0121, 0x0122, 0x0221, 0x0222, 0x1101, 0x1102, 0x1201, 0x1202,
    0x2101, 0x2102, 0x2201, 0x2202, 0x1111, 0x1112, 0x1211, 0x1212,
    0x2111, 0x1121, 0x2121, 0x2112, 0x2211, 0x1122, 0x1221, 0x2212,
    0x1222, 0x2122, 0x2221, 0x2222, 0, 0, 0, 0,
    0x0303, 0x3030, 0x0310, 0x0130, 0x0330, 0x0013, 0x0031, 0x0033,
    0x1300, 0x3100, 0x3300, 0x1003, 0x3001, 0x3003, 0x1310, 0x3130,
    0x3330, 0x1013, 0x3031, 0x3033, 0x0313, 0x0131, 0x0333, 0x1303,
    0x3101, 0x3303, 0x1313, 0x3131, 0x3333, 0x0110, 0x0011, 0x1001,
    0x1100, 0, 0, 0, 0x0001, 0x1000, 0x0100, 0x0010,
    0x0002, 0x2000, 0x0200, 0x0020, 0x0201, 0x1020, 0x0102, 0x2010,
];

/// Filled parts of U+1FB00..=U+1FB3B, two columns by three rows; bit 0 is the
/// upper left, bit 1 the upper right, and so on downwards.
#[rustfmt::skip]
const SIXTHS: [u8; 60] = [
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
    17, 18, 19, 20, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33,
    34, 35, 36, 37, 38, 39, 40, 41, 43, 44, 45, 46, 47, 48, 49, 50,
    51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62,
];

/// The same for U+1CD00..=U+1CDE5, two columns by four rows.
#[rustfmt::skip]
const EIGHTHS: [u8; 230] = [
    4, 6, 7, 8, 9, 11, 12, 13, 14, 16, 17, 18, 19, 21, 22, 23,
    24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39,
    41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56,
    57, 58, 59, 60, 61, 62, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74,
    75, 76, 77, 78, 79, 81, 82, 83, 84, 86, 87, 88, 89, 91, 92, 93,
    94, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110,
    111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126,
    127, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143,
    144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159,
    161, 162, 163, 164, 166, 167, 168, 169, 171, 172, 173, 174, 176, 177, 178, 179,
    180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 193, 194, 195, 196,
    197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212,
    213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228,
    229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 241, 242, 243, 244, 246,
    247, 248, 249, 251, 253, 254,
];

/// Edges of the slopes U+1FB3C..=U+1FB67: x1, y1, x2, y2 in halves of the
/// width and sixths of the height, with the filled side on the right hand.
#[rustfmt::skip]
const SLOPES: [(i32, i32, i32, i32); 44] = [
    (0, 4, 1, 6), (0, 4, 2, 6), (0, 2, 1, 6), (0, 2, 2, 6), (0, 0, 1, 6),
    (0, 2, 1, 0), (0, 2, 2, 0), (0, 4, 1, 0), (0, 4, 2, 0), (0, 6, 1, 0),
    (0, 4, 2, 2), (1, 6, 2, 4), (0, 6, 2, 4), (1, 6, 2, 2), (0, 6, 2, 2),
    (1, 6, 2, 0), (1, 0, 2, 2), (0, 0, 2, 2), (1, 0, 2, 4), (0, 0, 2, 4),
    (1, 0, 2, 6), (0, 2, 2, 4), (1, 6, 0, 4), (2, 6, 0, 4), (1, 6, 0, 2),
    (2, 6, 0, 2), (1, 6, 0, 0), (1, 0, 0, 2), (2, 0, 0, 2), (1, 0, 0, 4),
    (2, 0, 0, 4), (1, 0, 0, 6), (2, 2, 0, 4), (2, 4, 1, 6), (2, 4, 0, 6),
    (2, 2, 1, 6), (2, 2, 0, 6), (2, 0, 1, 6), (2, 2, 1, 0), (2, 2, 0, 0),
    (2, 4, 1, 0), (2, 4, 0, 0), (2, 6, 1, 0), (2, 4, 0, 2),
];

/// Coverage of the medium shade; its inverse is `255 - MEDIUM`.
const MEDIUM: u8 = 128;

/// Coverage (0-255) of each pixel of a `w` x `h` cell, or `None` when the
/// character is the font's business.
pub fn draw(c: char, w: usize, h: usize) -> Option<Vec<u8>> {
    let mut m = Mask { w, h, px: vec![0; w * h] };
    let code = c as usize;
    match code {
        0x2500..=0x257f => {
            let arms = LINES[code - 0x2500];
            if arms == 0 {
                return None;
            }
            m.lines([arms >> 12, arms >> 8 & 15, arms >> 4 & 15, arms & 15]);
            // Rounded corners: leave the corner pixel out.
            if (0x256d..=0x2570).contains(&code) {
                m.px[h / 2 * w + w / 2] = 0;
            }
        }
        0x2580 => m.fill(0, 0, w, h / 2, 255),
        0x2581..=0x2588 => m.fill(0, h - h * (code - 0x2580) / 8, w, h, 255),
        0x2589..=0x258f => m.fill(0, 0, (w * (0x2590 - code)).div_ceil(8), h, 255),
        0x2590 => m.fill(w / 2, 0, w, h, 255),
        0x2591..=0x2593 => m.fill(0, 0, w, h, (64 * (code - 0x2590)) as u8),
        0x2594 => m.fill(0, 0, w, h.div_ceil(8), 255),
        0x2595 => m.fill(w - w.div_ceil(8), 0, w, h, 255),
        0x2596..=0x259f => {
            // Quarters: 1 upper left, 2 upper right, 4 lower left, 8 lower right.
            let q = [4, 8, 1, 13, 9, 7, 11, 2, 6, 14][code - 0x2596];
            for (bit, x, y) in [(1, 0, 0), (2, w / 2, 0), (4, 0, h / 2), (8, w / 2, h / 2)] {
                if q & bit != 0 {
                    m.fill(x, y, if x == 0 { w / 2 } else { w }, if y == 0 { h / 2 } else { h }, 255);
                }
            }
        }
        0x25e2..=0x25e5 => m.shape(255, |x, y| match code {
            0x25e2 => x + y > 1.0,
            0x25e3 => y > x,
            0x25e4 => x + y < 1.0,
            _ => x > y,
        }),
        0x2800..=0x28ff => m.braille(code - 0x2800, |from, to| (from, to)),
        0x1fb00..=0x1fb3b => m.grid(SIXTHS[code - 0x1fb00], 3),
        0x1cd00..=0x1cde5 => m.grid(EIGHTHS[code - 0x1cd00], 4),
        0x1fb3c..=0x1fb67 => {
            let (x1, y1, x2, y2) = SLOPES[code - 0x1fb3c];
            let [x1, x2] = [x1, x2].map(|v| v as f32 / 2.0);
            let [y1, y2] = [y1, y2].map(|v| v as f32 / 6.0);
            m.shape(255, |x, y| (x2 - x1) * (y - y1) - (y2 - y1) * (x - x1) > 0.0);
        }
        // Quarters of the cell cut along both diagonals: three of them, one.
        0x1fb68..=0x1fb6f => m.shape(255, |x, y| {
            let side = match (y > x, x + y > 1.0) {
                (true, false) => 0,  // left
                (false, false) => 1, // upper
                (false, true) => 2,  // right
                (true, true) => 3,   // lower
            };
            (side == code & 3) == (code >= 0x1fb6c)
        }),
        0x1fb70..=0x1fb75 => {
            let n = code - 0x1fb6f;
            m.fill(w * n / 8, 0, w * (n + 1) / 8, h, 255);
        }
        0x1fb76..=0x1fb7b => {
            let n = code - 0x1fb75;
            m.fill(0, h * n / 8, w, h * (n + 1) / 8, 255);
        }
        0x1fb7c..=0x1fb81 => {
            let (left, right, up, low) = match code {
                0x1fb7c => (true, false, false, true),
                0x1fb7d => (true, false, true, false),
                0x1fb7e => (false, true, true, false),
                0x1fb7f => (false, true, false, true),
                _ => (false, false, true, true),
            };
            if left { m.fill(0, 0, w.div_ceil(8), h, 255); }
            if right { m.fill(w - w.div_ceil(8), 0, w, h, 255); }
            if up { m.fill(0, 0, w, h / 8, 255); }
            if low { m.fill(0, h - h / 8, w, h, 255); }
            if code == 0x1fb81 {
                m.fill(0, h * 2 / 8, w, h * 3 / 8, 255);
                m.fill(0, h * 4 / 8, w, h * 5 / 8, 255);
            }
        }
        0x1fb82..=0x1fb86 => m.fill(0, 0, w, h * [2, 3, 5, 6, 7][code - 0x1fb82] / 8, 255),
        0x1fb87..=0x1fb8b => m.fill(w - w * [2, 3, 5, 6, 7][code - 0x1fb87] / 8, 0, w, h, 255),
        0x1fb8c => m.fill(0, 0, w / 2, h, MEDIUM),
        0x1fb8d => m.fill(w / 2, 0, w, h, MEDIUM),
        0x1fb8e => m.fill(0, 0, w, h / 2, MEDIUM),
        0x1fb8f => m.fill(0, h / 2, w, h, MEDIUM),
        0x1fb90 => m.fill(0, 0, w, h, 255 - MEDIUM),
        0x1fb91 | 0x1fb92 | 0x1fb94 => {
            m.fill(0, 0, w, h, 255 - MEDIUM);
            match code {
                0x1fb91 => m.fill(0, 0, w, h / 2, 255),
                0x1fb92 => m.fill(0, h / 2, w, h, 255),
                _ => m.fill(w / 2, 0, w, h, 255),
            }
        }
        0x1fb9a => m.shape(255, |x, y| (y > x) == (x + y > 1.0)),
        0x1fb9b => m.shape(255, |x, y| (y > x) != (x + y > 1.0)),
        0x1fb9c => m.shape(MEDIUM, |x, y| x + y < 1.0),
        0x1fb9d => m.shape(MEDIUM, |x, y| x > y),
        0x1fb9e => m.shape(MEDIUM, |x, y| x + y > 1.0),
        0x1fb9f => m.shape(MEDIUM, |x, y| y > x),
        _ => return None,
    }
    Some(m.px)
}

/// Braille as square dots with gaps, where [`draw`] makes blocks that touch.
/// Each dot is in the middle of its share of the cell, so that the spacing
/// goes on in the next cell. `None` for other characters.
pub fn braille_dots(c: char, w: usize, h: usize) -> Option<Vec<u8>> {
    let bits = (c as usize).checked_sub(0x2800).filter(|b| *b < 256)?;
    let mut m = Mask { w, h, px: vec![0; w * h] };
    let size = ((w / 2).min(h / 4) / 2).max(1);
    m.braille(bits, |from, to| {
        let start = from + (to - from).saturating_sub(size) / 2;
        (start, start + size)
    });
    Some(m.px)
}

struct Mask {
    w: usize,
    h: usize,
    px: Vec<u8>,
}

impl Mask {
    /// Pixels from (x0, y0) up to, not including, (x1, y1).
    fn fill(&mut self, x0: usize, y0: usize, x1: usize, y1: usize, v: u8) {
        for y in y0..y1.min(self.h) {
            self.px[y * self.w + x0..y * self.w + x1.min(self.w)].fill(v);
        }
    }

    /// Two columns by `rows`, filled where `bits` says.
    fn grid(&mut self, bits: u8, rows: usize) {
        let (w, h) = (self.w, self.h);
        for i in 0..rows * 2 {
            if bits >> i & 1 == 1 {
                let (x, y) = (i % 2, i / 2);
                self.fill(w * x / 2, h * y / rows, w * (x + 1) / 2, h * (y + 1) / rows, 255);
            }
        }
    }

    /// Braille: two columns by four rows. `part` says which pixels (from, to)
    /// a dot takes of its share of the width or height.
    fn braille(&mut self, bits: usize, part: impl Fn(usize, usize) -> (usize, usize)) {
        let (w, h) = (self.w, self.h);
        // Dots 1 to 8: the lowest row was added to the script last.
        for (i, (col, row)) in [(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2), (0, 3), (1, 3)].into_iter().enumerate() {
            if bits >> i & 1 == 1 {
                let (x0, x1) = part(w * col / 2, w * (col + 1) / 2);
                let (y0, y1) = part(h * row / 4, h * (row + 1) / 4);
                self.fill(x0, y0, x1, y1, 255);
            }
        }
    }

    /// Coverage `v` where `inside(x, y)` holds, with x and y from 0 to 1.
    /// Smooth edges: each pixel is looked at in 8 x 8 places.
    fn shape(&mut self, v: u8, inside: impl Fn(f32, f32) -> bool) {
        for (i, px) in self.px.iter_mut().enumerate() {
            let (x, y) = (i % self.w, i / self.w);
            let hits = (0..64)
                .filter(|k| {
                    // Off centre, so that no place lies on a diagonal.
                    let fx = x as f32 + ((k % 8) as f32 + 0.45) / 8.0;
                    let fy = y as f32 + ((k / 8) as f32 + 0.53) / 8.0;
                    inside(fx / self.w as f32, fy / self.h as f32)
                })
                .count();
            *px = (hits * v as usize / 64) as u8;
        }
    }

    fn lines(&mut self, [up, right, down, left]: [u16; 4]) {
        let (cx, cy) = (self.w / 2, self.h / 2);
        // Pixels before and after the centre line: light 1 wide, heavy 2,
        // double 3 with the middle taken out afterwards.
        let before = |k: u16| usize::from(k > 1);
        let after = |k: u16| usize::from(k == 3);
        let (across, along) = (left.max(right), up.max(down));
        for (k, x0, x1) in [(left, 0, cx + after(along) + 1), (right, cx - before(along), self.w)] {
            if k > 0 {
                self.fill(x0, cy - before(k), x1, cy + after(k) + 1, 255);
            }
        }
        for (k, y0, y1) in [(up, 0, cy + after(across) + 1), (down, cy - before(across), self.h)] {
            if k > 0 {
                self.fill(cx - before(k), y0, cx + after(k) + 1, y1, 255);
            }
        }
        // The gap of a double line stops at a single line it meets.
        let stop = |other: u16| usize::from(other == 1 || other == 2);
        if left == 3 { self.fill(0, cy, cx + 1 - stop(along), cy + 1, 0); }
        if right == 3 { self.fill(cx + stop(along), cy, self.w, cy + 1, 0); }
        if up == 3 { self.fill(cx, 0, cx + 1, cy + 1 - stop(across), 0); }
        if down == 3 { self.fill(cx, cy + stop(across), cx + 1, self.h, 0); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show(c: char) -> Vec<String> {
        draw(c, 8, 16).unwrap().chunks(8).map(|r| r.iter().map(|v| if *v > 0 { '#' } else { '.' }).collect()).collect()
    }

    #[test]
    fn halves_fill_the_cell_together() {
        for (a, b) in [('\u{2580}', '\u{2584}'), ('\u{258c}', '\u{2590}'), ('\u{259a}', '\u{259e}'), ('\u{2599}', '\u{259d}')] {
            let (a, b) = (draw(a, 8, 16).unwrap(), draw(b, 8, 16).unwrap());
            assert!(a.iter().zip(&b).all(|(p, q)| (*p == 255) != (*q == 255)));
        }
        assert!(draw('\u{2588}', 8, 16).unwrap().iter().all(|v| *v == 255));
    }

    #[test]
    fn parts_of_a_cell_add_up() {
        // Characters that together fill a cell once.
        for (a, b) in [
            ('\u{1fb00}', '\u{1fb3b}'), // sixth 1, all but sixth 1
            ('\u{1fb0e}', '\u{1fb2d}'), // upper two thirds, lower third
            ('\u{1fb3c}', '\u{1fb52}'),
            ('\u{1fb68}', '\u{1fb6c}'),
            ('\u{1fb6b}', '\u{1fb6f}'),
            ('\u{1fb82}', '\u{2586}'),
            ('\u{1fb87}', '\u{258a}'),
            ('\u{1fb9a}', '\u{1fb9b}'),
            ('\u{25e2}', '\u{25e4}'),
            ('\u{2592}', '\u{1fb90}'),
        ] {
            let (p, q) = (draw(a, 8, 16).unwrap(), draw(b, 8, 16).unwrap());
            for (i, (p, q)) in p.iter().zip(&q).enumerate() {
                let sum = *p as i32 + *q as i32;
                assert!((253..=255).contains(&sum), "{a} {b} pixel {i}: {sum}");
            }
        }
    }

    #[test]
    fn newer_blocks_are_all_drawn() {
        let codes = (0x1fb00..=0x1fb92).chain([0x1fb94]).chain(0x1fb9a..=0x1fb9f).chain(0x1cd00..=0x1cde5);
        for code in codes {
            let c = char::from_u32(code).unwrap();
            let m = draw(c, 8, 16).unwrap_or_else(|| panic!("{code:x}"));
            assert!(m.iter().any(|v| *v > 0), "{code:x} is empty");
            assert_eq!(unicode_width::UnicodeWidthChar::width(c), Some(1), "{code:x}");
        }
    }

    #[test]
    fn braille_is_where_unicode_has_it() {
        // Dots 1, 5 and 7: upper left, second row right, lowest row left.
        let text = |m: Vec<u8>| -> Vec<String> {
            m.chunks(8).map(|r| r.iter().map(|v| if *v > 0 { '#' } else { '.' }).collect()).collect()
        };
        let s = text(draw('\u{2851}', 8, 16).unwrap());
        assert_eq!([&s[0], &s[3], &s[4], &s[7], &s[8], &s[11], &s[12], &s[15]],
            ["####....", "####....", "....####", "....####", "........", "........", "####....", "####...."]);
        let s = text(braille_dots('\u{2851}', 8, 16).unwrap());
        assert_eq!(&s[..4], ["........", ".##.....", ".##.....", "........"]);
        assert_eq!(&s[4..8], ["........", ".....##.", ".....##.", "........"]);
        assert_eq!(&s[8..12], ["........"; 4]);
        assert_eq!(&s[12..], ["........", ".##.....", ".##.....", "........"]);
        for f in [draw, braille_dots] {
            assert!(f('\u{2800}', 8, 16).unwrap().iter().all(|v| *v == 0), "blank");
        }
        assert!(braille_dots('a', 8, 16).is_none() && braille_dots('\u{2900}', 8, 16).is_none());
    }

    #[test]
    fn braille_blocks_equal_the_block_characters() {
        for (braille, block) in [('\u{28ff}', '\u{2588}'), ('\u{2847}', '\u{258c}'), ('\u{281b}', '\u{2580}'), ('\u{28e4}', '\u{2584}')] {
            assert_eq!(draw(braille, 8, 16), draw(block, 8, 16), "{braille} {block}");
        }
    }

    #[test]
    fn braille_works_in_every_cell_size() {
        for (w, h) in (1..40).flat_map(|w| (1..80).map(move |h| (w, h))) {
            for (f, dots) in [(draw as fn(char, usize, usize) -> _, false), (braille_dots, true)] {
                let of = |bits: u32| f(char::from_u32(0x2800 + bits).unwrap(), w, h).unwrap();
                let all = of(255);
                let parts: Vec<_> = (0..8).map(|i| of(1 << i)).collect();
                if dots || w > 1 && h > 3 {
                    assert!(parts.iter().all(|d| d.contains(&255)), "{w}x{h}: a dot is missing");
                }
                for i in 0..w * h {
                    let n = parts.iter().filter(|d| d[i] > 0).count();
                    assert_eq!(n > 0, all[i] > 0, "{w}x{h}");
                    if !dots {
                        assert_eq!(n, 1, "{w}x{h}: blocks leave a gap or overlap");
                    } else if w >= 4 && h >= 8 {
                        assert!(n < 2, "{w}x{h}: dots overlap");
                    }
                }
            }
        }
    }

    #[test]
    fn lines_reach_the_edges_they_name() {
        for code in 0x2500..0x2580u32 {
            let c = char::from_u32(code).unwrap();
            let Some(m) = draw(c, 8, 16) else { continue };
            let arms = LINES[code as usize - 0x2500];
            let any = |f: &dyn Fn(usize) -> usize, n: usize| (0..n).any(|i| m[f(i)] > 0);
            assert_eq!(any(&|x| x, 8), arms >> 12 > 0, "{c} up");
            assert_eq!(any(&|y| y * 8 + 7, 16), arms >> 8 & 15 > 0, "{c} right");
            assert_eq!(any(&|x| 15 * 8 + x, 8), arms >> 4 & 15 > 0, "{c} down");
            assert_eq!(any(&|y| y * 8, 16), arms & 15 > 0, "{c} left");
        }
    }

    #[test]
    fn double_corners_are_open_inside() {
        let s = show('\u{2554}');
        assert_eq!(&s[6..11], ["........", "...#####", "...#....", "...#.###", "...#.#.."]);
        assert_eq!(show('\u{256c}')[8], "........");
    }

    #[test]
    fn letters_are_left_to_the_font() {
        assert!(draw('a', 8, 16).is_none() && draw('\u{2571}', 8, 16).is_none() && draw('\u{25a0}', 8, 16).is_none());
    }
}
