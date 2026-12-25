# Curated Icon Manifest

Vellum uses **Phosphor Icons** (MIT License) as its curated base icon set, compiled selectively into the binary via `build.rs` and rasterized through `resvg` + `tiny-skia`.

## Why Phosphor for Dense 16 px Editor Toolbars

- **Baked `fill="currentColor"` paths (`viewBox="0 0 256 256"`):** crisp rasterization at `16x16` and `20x20` without fractional stroke-width blur.
- **Native weight pairs (`regular` + `fill`):** inactive toolbar/panel icons render in `regular`, while the active tool or toggled state switches to `fill` automatically.
- **Permissive MIT license:** fully compatible with Apache-2.0 (`ui8kit`, `vellum`) and GPL-3.0 (`layouter`).

## Custom Editor Slots

A small set of Figma-specific geometry symbols (`auto-layout-hug`, `auto-layout-fill`, `constraints-box`, `component-diamond`, `instance-diamond`) lives in `assets/icons/editor/` as `24x24` `fill="currentColor"` SVGs matching Phosphor's optical weight.

Host applications can register additional SVG icons at compile time or runtime through `ui8kit`'s icon registry without modifying `vellum`.

The machine-readable manifest is pinned in [`specs/icons.json`](../specs/icons.json).
