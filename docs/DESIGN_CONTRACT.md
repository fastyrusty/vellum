# Vellum Design & Panel Contract

This document freezes the visual geometry, 12 headless panel primitives, interaction mechanics, theme tokens, and i18n rules for `fastyrusty/vellum`. Every measurement obeys the strict UI8Kit **8+4 px grid**: all layout dimensions, panel widths, row heights, and outer paddings are multiples of `8 px`; `4 px` is permitted only inside compact controls (inner icon-to-label gap, micro padding, border-aligned badges). `36 px` and other half-steps are forbidden.

## 1. Workbench Shell Geometry

Target viewports: Desktop `1440x900` (primary), Compact `1024x720`, Narrow `< 768` (collapsible side drawers).

| Region | Default Size | Bounds (8 px step) | Grid & Surface Rules |
| --- | --- | --- | --- |
| Top Bar | `h: 40 px` (`5u`) | Fixed `40 px` | `pad: [0, 8]`, `gap: 8`, `fill: card`, `1 px` bottom `border`. Holds app menu, document tabs, zoom pill, `ThemeMode` toggle, Settings button. |
| Left Dock | `w: 240 px` (`30u`) | `200..360 px` | `fill: card`, `1 px` right `border`. Vertical split: collapsible `PageList` (top) + `LayerTree` (fill). |
| Canvas Viewport | `fill` | Min `320x320 px` | `fill: canvas-bg`. Blueprint grid (`8 px` minor, `64 px` major), optional `24 px` (`3u`) rulers, pan/zoom camera, host scene overlay. |
| Floating Bottom Toolbar | `h: 48 px` (`6u`) | Centered, `bottom: 16 px` | `fill: popover`, `1 px` `border`, `radius: 12 px` (`rounded-xl`), `pad: 4`, `gap: 4`, elevated shadow. Tool buttons are `40x40 px` (`5u x 5u`, `radius: 8 px`) with `16 px` centered Phosphor icon (`regular` inactive, `fill` active). |
| Right Dock (Inspector) | `w: 280 px` (`35u`) | `240..360 px` | `fill: card`, `1 px` left `border`. Vertical scroll of `PropertySection` blocks separated by `1 px` `border` dividers. |

## 2. The 12 Headless Panel Primitives

Decomposed after the headless-first architecture of OpenPencil SDK, implemented in pure Rust inside `vellum` with zero styling leakage from host apps:

1. **`Workbench`** — Coordinates top bar, resizable left/right docks, canvas viewport, floating bottom toolbar, and modal/popover overlay layer.
2. **`Toolbar`** — Fixed floating bottom canvas toolbar. Renders host-registered tool groups separated by `1 px` vertical dividers (`h: 24 px`), active tool highlight (`fill: primary`, `fg: primary-foreground`, `fill` icon weight), and keyboard shortcut tooltip.
3. **`PageList`** — Collapsible page switcher inside Left Dock (`32 px` rows, `pad: [0, 8]`, add `+` action, double-click inline rename, reorder).
4. **`LayerTree`** — Hierarchical node list (`32 px` rows, `16 px` indent per depth level, `4 px` inner gap). Supports expand/collapse chevron, type icon, inline rename (`F2` / double-click), hover-revealed visibility (`eye`) and lock (`lock`) `24x24 px` icon toggles, drag-and-drop reparent/reorder, and full keyboard navigation (`Up/Down/Left/Right`, `Shift` range select).
5. **`PropertySection`** — Inspector group header (`h: 32 px`, `pad: [0, 16]`, title in `12 px` semibold, optional `+` / collapse action) + body (`pad: [8, 16, 16, 16]`, `gap: 8`).
6. **`PropertyList`** — Dense 2-column `property_rows` layout (inspired by FigCraft `property_rows.rs`): `32 px` row height, `8 px` column gap, `4 px` inner prefix/unit spacing, `Mixed` placeholder state for multi-selection.
7. **`NumberField`** — Numeric input (`h: 32 px`, `radius: 6 px` / `8 px` token, `pad: [0, 8]`) with three FigCraft-grade interactions:
   - **`field_math`:** evaluates inline arithmetic (`120+8`, `256/2`, `64*1.5`) on `Enter` or blur.
   - **`scrub`:** horizontal pointer drag on the prefix label (`X`, `Y`, `W`, `H`, `R`) increments value by `1` (`Shift` = `8` grid unit, `Alt` = `0.1`).
   - **`field_wheel`:** mouse wheel over focused field steps value with the same modifiers.
8. **`SegmentedControl`** — Compact `h: 32 px` pill group (`pad: 4`, `gap: 4`, `fill: muted`, active segment `fill: background`) for alignment, sizing mode (`Fixed / Hug / Fill`), text alignment, and `ThemeMode`.
9. **`ColorPicker`** — Anchored popover (`w: 240 px`, `pad: 16`, `gap: 8`) with SV square, hue/alpha sliders, hex + opacity `NumberField`, and a host-supplied semantic token list slot.
10. **`FillPicker`** — Stackable paint rows inside `PropertySection`: color swatch (`16x16 px`, `radius: 4 px`), hex/token label, opacity `%`, visibility toggle, and remove `-` button.
11. **`FontPicker`** — Typography inspector block: font family `ComboMenu`, weight `ComboMenu`, size & line-height `NumberField` pair, alignment `SegmentedControl`.
12. **`Popover` / `ComboMenu`** — Viewport-clamped floating surface (`fill: popover`, `1 px` `border`, `radius: 8 px`, `pad: 4`, `32 px` menu rows) for dropdowns, context menus, and command palette (`Ctrl/Cmd+K`).

## 3. Command Bus & Undo/Redo

Every toolbar click, menu action, inspector commit, and keyboard shortcut dispatches through `CommandRegistry`:

- `dispatch(&mut host, CommandId, Payload) -> Vec<Effect>`
- `UndoStack` records reversible commands (`apply` / `invert`) with coalescing for continuous drags and `NumberField` scrubs.
- Host apps (such as `layouter`) register domain tools and commands at startup; the same registry exposes them to UI, CLI, and future MCP/AI adapters without duplicating logic.

## 4. Theme Modes & Semantic Tokens

`ui8kit` and `vellum` support `ThemeMode::System | Light | Dark` out of the box:

- Default is `ThemeMode::System`, resolved from the OS appearance before the first frame (no light/dark flash on startup).
- Users can switch modes live from the Top Bar or Settings.
- All panel surfaces bind strictly to semantic roles (no raw hex in widgets):
  - Standard UI8Kit roles: `background`, `foreground`, `card`, `card-foreground`, `popover`, `popover-foreground`, `muted`, `muted-foreground`, `border`, `input`, `ring`, `primary`, `primary-foreground`, `accent`, `accent-foreground`, `destructive`.
  - Vellum canvas extensions: `canvas-bg`, `canvas-grid-minor`, `canvas-grid-major`, `selection-stroke`, `selection-fill`, `guide-stroke`.

## 5. Language & Localization Policy

- **English-only** across all source code, comments, identifiers, docs, commit messages, and default UI copy.
- Localization is opt-in via a `Locale` trait/table in Settings (`en` built-in default; optional `locales/ru.json` or other language packs loaded only when selected by the user).
- CI enforces `scripts/check-english.sh` so no non-ASCII Cyrillic leaks into source or documentation outside `locales/ru.*`.

---

## 9. Right Dock / Inspector Contract (FigCraft Parity, 8+4 px Grid)

The Right Dock (`280 px` fixed width, scrollable vertically, `12 px` horizontal padding, `8 px` vertical gap between rows, `1 px` hairline dividers between sections) hosts all inspector controls using strict `8+4 px` geometry (no `36 px` heights):

1. **Inspector `TabBar` (`32 px` height):**
   - Tabs: `Design` | `Code` | `Variables` (`4 px` inner padding, `6 px` active pill radius).
2. **`AlignmentBar` (`32 px` height, `Design` tab header):**
   - 6 alignment icon buttons (`align-left`, `align-center-horizontal`, `align-right`, `align-top`, `align-center-vertical`, `align-bottom`) + 2 distribute buttons (`24x24 px` hit targets, `4 px` gap).
3. **`Position & Size` (`PropertySection`):**
   - `NumberPair`: `X`, `Y` (`28 px` input height, `4 px` inner pad, `field_math` + drag-scrub + scroll-wheel).
   - `NumberPair`: `W`, `H` + optional aspect-ratio lock toggle (`24x24 px`).
   - `NumberSingle`: `Rotation` (`deg`) + `Constraints` (`constraints-box` icon + H/V dropdowns).
4. **`Auto Layout` (`PropertySection`, shown for container/frame nodes):**
   - `SegmentedControl` (`28 px` height): `None` | `Horizontal` | `Vertical`.
   - `NumberPair`: `Gap`, `Padding` (uniform or 4-side expand).
   - Sizing mode pills (`auto-layout-hug`, `auto-layout-fill`, `Fixed`) + `3x3` alignment grid (`48x48 px`) + `Clip content` toggle (`20x12 px` switch).
5. **`Appearance` (`PropertySection`):**
   - `NumberPair`: `Opacity` (`0..100%` with inline slider/scrub) and `Corner Radius` (`R`, expandable to 4 corners).
   - `Dropdown` (`28 px` height): `Blend Mode` (`Normal`, `Multiply`, `Screen`, `Overlay`).
6. **`Typography` (`PropertySection`, shown for `Text` nodes):**
   - `FontPicker` (`28 px` dropdown showing loaded system/local fonts + missing-font badge).
   - `NumberPair`: `Weight` (`Dropdown`) and `Size` (`NumberField`).
   - `NumberPair`: `Line Height` and `Letter Spacing`.
   - `SegmentedControl`: `Left` | `Center` | `Right` | `Justify`.
7. **Repeatable Layer Lists (`Fills`, `Strokes`, `Effects`):**
   - Section header (`28 px` height) with `+` (`plus`) add button.
   - Each item row (`28 px` height): `16x16 px` color swatch (opens `ColorPopover` with HEX/RGBA + `HostColorToken` picker), value readout/input, visibility toggle (`eye` / `eye-slash`), and remove (`minus`) button.
   - `Strokes` adds width (`NumberField`) and position (`Inside` | `Center` | `Outside`).
   - `Effects` supports `Drop Shadow` (`X`, `Y`, `Blur`, `Spread`, color) and `Layer Blur`.
8. **`Variables` Tab:**
   - Variable collection mode switchers (e.g., `Light` / `Dark`) + semantic token table.
9. **`Code` Tab & `Export` Section:**
   - Live Tailwind v4 utility readout + `Copy Tailwind CSS` primary button (`32 px` height).
   - `Export` controls: format (`PNG`, `SVG`, `.figcraft`) + scale (`1x`, `2x`) + `Export` button (`32 px` height).

### Canvas Selection Chrome
- Active node selection outline: `1 px` accent blue (`#2563EB`) instead of heavy black so it never collides with node strokes.
- Resize handles: `6x6 px` white fill with `1 px` `#2563EB` border on all 8 points (4 corners + 4 midpoints).
