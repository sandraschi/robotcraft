# STALE - parity stills (2026-10-30)

The PNGs in this folder predate the 0.8.8 theme rework (14 pages, old washed-out
palette) and the honesty banners. They do **not** match the current UI.

Regen is blocked, not skipped: `cargo test -p saschirob-app -- --ignored write_stills`
panics in `epaint` font handling - `No glyph for "📍" (U+1F4CD) in Proportional`
(installed fonts: Ubuntu-Light, egui-icons). The dashboard hero uses map-pin/emoji
glyphs the kittest font stack cannot rasterize.

Unblock options: install a font with emoji coverage for the test harness, add a
`FontProvider`/`GlyphRasterizer`, or drop emoji from the rendered pages. Then run
`just stills`, review the diff (only touched pages should change), and delete this file.
