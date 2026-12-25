# Vellum

**Vellum** is a document-agnostic native Rust panel and workbench engine built on [`fastyrusty/ui8kit`](https://github.com/fastyrusty/ui8kit) (`Iced` with `wgpu` + `tiny-skia`).

Named after architectural drafting paper, Vellum provides the reusable chrome, inspector panels, floating canvas toolbar, keyboard navigation, and command bus for Figma-like native desktop editors — without knowing anything about `.fig`, `.figcraft`, `.sketch`, `.pen`, Tailwind, or any host document format.

## Architecture Boundary

- **Depends on:** `fastyrusty/ui8kit` (Apache-2.0)
- **Consumed by:** host applications such as [`fastyrusty/layouter`](https://github.com/fastyrusty/layouter) (GPL-3.0)
- **Owns:** 3-panel `Workbench` shell, 12 headless panel primitives, `NumberField` math/scrub/wheel mechanics, `CommandRegistry` + `UndoStack`, `ThemeMode::System | Light | Dark` tokens, and i18n hooks (`en` default; optional locales in Settings).
- **Never owns:** file codecs, styling frameworks (Tailwind), design tokens of the user's document, or cloud/collaboration networking.

## Specifications

- [Design & Panel Contract](docs/DESIGN_CONTRACT.md) — 8+4 px grid geometry, 3-panel `Workbench`, floating bottom canvas toolbar, 12 headless primitives, inspector `property_rows`, `ThemeMode`, and command bus.
- [Curated Icon Manifest](docs/ICONS.md) — Phosphor Icons (MIT) `regular`/`fill` pairs and custom editor SVG slots (`specs/icons.json`).

## License

Apache License 2.0. See [LICENSE](LICENSE).
