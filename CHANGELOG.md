# Changelog — rs-mrxvt

## 0.1.7 — 2026-12-31

### Fixed

- On Wayland (sway and others) the window never appeared: the program waited
  for the compositor, which waited for the first picture. Output of a running
  command also only showed up when a key or the mouse was used.
- Fast typing lost characters in the window: of several keys waiting at once
  only the first was used.
- Inside another terminal, a paste of more than 1024 characters stopped until
  the next key.

## 0.1.6 — 2026-12-31

### Added

- `ui.font`: a family name or font file for the window, and `ui.font_size`.
  `Ctrl` with `+`, `-` and `0` changes the size while running. The size
  follows the scale of the screen; it was 14 pixels everywhere.
- Fonts are read from the installed files, not through the X server or
  fontconfig. Without DejaVu another fixed-width font is used; the window
  did not open.
- Characters the font lacks (Chinese, Japanese, Korean, Hebrew, symbols, some
  emoji) come from the other installed fonts in place of an empty box, and
  wide ones take their two cells.
- Bold and italic use the family's own files; they were made from the plain
  one, which is still done for fonts without them.

### Fixed

- Very many different characters could fill the wgpu renderer's glyph
  texture, and further ones stayed invisible.

## 0.1.5 — 2026-12-31

### Fixed

- The wgpu renderer ended the program when the window became wider or taller
  than 2048 pixels, as on a large screen. It now uses the size the graphics
  card really supports.
- `gpu.min_texture_size` above 2048 turned down every graphics card.

## 0.1.4 — 2026-12-31

### Fixed

- Braille (U+2800 to U+28FF), used for graphs and art, showed as empty boxes,
  because DejaVu Sans Mono lacks it. The window now draws it itself: as solid
  blocks that touch, two by four per cell, or as evenly spaced dots with
  `braille = "dots"` under `[ui]`. The idea of block braille is from the
  Blopinus font by clort81.

## 0.1.3 — 2026-12-30

### Fixed

- Block characters (halves, quarters, eighths, shades) and lines came from
  the font and left gaps between cells. The window now draws U+2500 to
  U+259F itself (`src/ui/boxdraw.rs`), so ANSI art and frames are closed.
  The same goes for the sixths, eighths, slopes, triangles and shades of
  newer art (U+1FB00 to U+1FB9F, U+1CD00 to U+1CDE5), which the font lacks.
  Dashed lines and diagonals still come from the font.
- Shades are a solid blend of text and background color. The software
  renderer rounded each part on its own, so a shade over its own color came
  out one step darker than the block next to it.
- The wgpu renderer showed every color too bright: sRGB values were handed
  to the graphics card as linear ones.
- Bold and italic text was drawn like plain text; underline, strikethrough
  and hidden text were ignored in the window. The text mode now passes on
  strikethrough, hidden text and all kinds of underline.
- The text mode sent 24-bit colors to every terminal. Where the terminal
  does not take them, it uses the nearest of the 256 colors.

## 0.1.2 — 2026-12-25

### Fixed

- `terminal.shell` was ignored for login-shell tabs, which is the default:
  portable-pty picked `$SHELL` itself. The configured shell now runs as
  the login shell; a profile `env.SHELL` still overrides it.
- PTY output flood: the per-tab reader channel was unbounded (memory grew
  without limit under `cat /dev/urandom`) and one poll could keep
  draining forever, freezing input. The channel holds 64 chunks
  (backpressure to the child) and a poll parses at most 1 MiB.
- Mouse coordinates past the grid (a window that grew between the grid
  resize and the mouse event) could index the grid out of bounds and
  panic during selection; `grid_point` clamps to the grid.
- Broadcast to all tabs stopped at the first tab whose write failed; the
  remaining tabs now still get the input and the first error is reported.
- Quitting waited up to a full config-poll interval for the config watcher
  thread; it now stops within 50 ms.
- `install.sh`: `--no-features` (documented in the README) did not exist
  and was taken as the install prefix; unknown options now fail. The man
  page directory was only created when it already existed.
- `make dist` ran `cargo clean` first and archived `.` with no top folder;
  it now keeps `target/` and unpacks into `rs-mrxvt/`.

### Changed

- Default install prefix is `/usr` (Makefile and install.sh): the binary
  goes to `/usr/bin`.
- New man page `docs/rs-mrxvt.1`, installed by both install paths; the
  `.desktop` install branch for a file that never existed is gone.
- License identifiers: SPDX headers said `GPL-2.0-only` while the header
  text, Cargo.toml and LICENSE say version 2 or later; all are
  `GPL-2.0-or-later` now. CONTRIBUTING.md and the blog post said MIT.
- Cargo.toml repository/homepage and the blog post links point at
  https://github.com/dcosnet/rs-mrxvt instead of example.com.
- Three new tests (login shell, flood bound, grid clamp); 259 tests.

## 0.1.1 and earlier

See the git history (`git log`).
