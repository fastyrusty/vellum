# vellum

Domain-agnostic native Rust panel and workbench engine built on [`ui8kit`](https://github.com/fastyrusty/ui8kit).

Licensed under the **Apache-2.0** license.

## Scope

- Implements the strict UI8Kit **8+4 px** workbench shell (`TopBar`, `LeftDock`, `CanvasViewport`, fixed `FloatingBottomToolbar`, `RightDock`) specified in [`docs/DESIGN_CONTRACT.md`](docs/DESIGN_CONTRACT.md).
- Provides all **12 headless panel primitives**: `Workbench`, `Toolbar`, `PageList`, `LayerTree`, `PropertySection`, `PropertyList`, `NumberField` (`field_math` + `scrub` + `wheel`), `SegmentedControl`, `ColorPicker`, `FillPicker`, `FontPicker`, and `Popover` / `ComboMenu`.
- Provides `CommandRegistry` + `UndoStack` with drag/scrub coalescing.
- Supports `ThemeMode::{System, Light, Dark}` with semantic `CanvasPalette` roles.
- Contains **no** file-format codecs (`.fig`, `.figcraft`, `.sketch`, `.pen`), CSS frameworks, or design-system tokens.

## Verification

```bash
bash scripts/check-english.sh
cargo test
cargo clippy --all-targets -- -D warnings
```
