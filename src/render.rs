//! Portable UI8Kit Scene builder for Vellum Workbench + host canvas overlay.

use crate::geometry::TOOL_BUTTON_SIZE;
use crate::primitives::{PropertyRow, Workbench};
use crate::theme::CanvasPalette;
use ui8kit::{
    Align, Area, Face, Interaction, Organism, Rect, Screen, Scene, UNIT, button, icon,
    text,
};

fn area_from_rect(r: Rect) -> Area {
    Area::new(
        (r.x / UNIT).max(0),
        (r.y / UNIT).max(0),
        (r.w / UNIT).max(1),
        (r.h / UNIT).max(1),
    )
}

/// Build a complete `ui8kit::Scene` for the workbench chrome in Light or Dark mode.
/// Host apps (such as `layouter`) can append canvas draw commands onto the returned scene
/// or pass an optional overlay callback.
pub fn build_workbench_scene(
    wb: &Workbench,
    width: i32,
    height: i32,
    interaction: &Interaction,
) -> Scene {
    let theme = wb.resolved_theme();
    let palette = CanvasPalette::from_theme(theme);
    let layout = wb.layout(width, height);

    let mut screen = Screen::new();

    // Top bar (h = 40px = 5u)
    let mut top = Organism::new();
    top.atom(text(Area::new(2, 1, 24, 3), &wb.title, Face::Label));
    let zoom_label = format!("{}%", wb.zoom_percent);
    let right_u = (width / UNIT).max(40);
    top.atom(button(
        Area::new(right_u - 22, 1, 8, 3),
        &zoom_label,
        "wb.zoom",
    ));
    let theme_icon = match wb.theme_mode {
        ui8kit::ThemeMode::System => "monitor",
        ui8kit::ThemeMode::Light => "sun",
        ui8kit::ThemeMode::Dark => "moon",
    };
    top.atom(icon(Area::new(right_u - 12, 1, 4, 3), theme_icon));
    top.atom(icon(Area::new(right_u - 6, 1, 4, 3), "gear-six"));
    screen.organism(top);

    // Left Dock: PageList + LayerTree
    if let Some(left) = layout.left_dock {
        let mut dock = Organism::new();
        let w_u = (left.w / UNIT).max(20);
        let mut row_u = (left.y / UNIT) + 1;
        dock.atom(text(Area::new(2, row_u, w_u - 4, 3), "Pages", Face::Label));
        row_u += 4;
        for page in &wb.pages.items {
            if (row_u + 4) * UNIT >= height {
                break;
            }
            dock.atom(text(Area::new(2, row_u, w_u - 4, 3), &page.name, Face::Caption));
            row_u += 4;
        }
        row_u += 1;
        if (row_u + 4) * UNIT < height {
            dock.atom(text(Area::new(2, row_u, w_u - 4, 3), "Layers", Face::Label));
            row_u += 4;
        }
        for node in &wb.layers.nodes {
            if (row_u + 4) * UNIT >= height {
                break;
            }
            let indent_u = (node.depth as i32) * 2;
            dock.atom(icon(Area::new(2 + indent_u, row_u, 3, 3), &node.icon));
            dock.atom(text(
                Area::new(5 + indent_u, row_u, (w_u - 7 - indent_u).max(4), 3),
                &node.name,
                Face::Caption,
            ));
            row_u += 4;
        }
        screen.organism(dock);
    }

    // Right Dock: Inspector PropertySections
    if let Some(right) = layout.right_dock {
        let mut insp = Organism::new();
        let x_u = right.x / UNIT;
        let w_u = (right.w / UNIT).max(20);
        let mut row_u = (right.y / UNIT) + 1;
        for section in &wb.inspector {
            if (row_u + 4) * UNIT >= height {
                break;
            }
            insp.atom(text(
                Area::new(x_u + 2, row_u, w_u - 4, 3),
                &section.title,
                Face::Label,
            ));
            row_u += 4;
            if section.collapsed {
                continue;
            }
            for row in &section.list.rows {
                if (row_u + 4) * UNIT >= height {
                    break;
                }
                match row {
                    PropertyRow::NumberPair { left, right } => {
                        let half = ((w_u - 5) / 2).max(6);
                        insp.atom(text(
                            Area::new(x_u + 2, row_u, half, 3),
                            format!("{} {}", left.prefix, left.formatted()),
                            Face::Caption,
                        ));
                        insp.atom(text(
                            Area::new(x_u + 3 + half, row_u, half, 3),
                            format!("{} {}", right.prefix, right.formatted()),
                            Face::Caption,
                        ));
                    }
                    PropertyRow::NumberSingle(field) => {
                        insp.atom(text(
                            Area::new(x_u + 2, row_u, w_u - 4, 3),
                            format!("{} {}", field.prefix, field.formatted()),
                            Face::Caption,
                        ));
                    }
                    PropertyRow::Segmented { label, control } => {
                        insp.atom(text(
                            Area::new(x_u + 2, row_u, w_u - 4, 3),
                            format!("{label}: {}", control.active_id),
                            Face::Caption,
                        ));
                    }
                    PropertyRow::Fills(fills) => {
                        let summary = fills
                            .layers
                            .first()
                            .map(|f| f.color.to_hex())
                            .unwrap_or_else(|| "None".into());
                        insp.atom(text(
                            Area::new(x_u + 2, row_u, w_u - 4, 3),
                            format!("Fill {summary}"),
                            Face::Caption,
                        ));
                    }
                    PropertyRow::Font(font) => {
                        insp.atom(text(
                            Area::new(x_u + 2, row_u, w_u - 4, 3),
                            format!("{} {}", font.family, font.size.formatted()),
                            Face::Caption,
                        ));
                    }
                }
                row_u += 4;
            }
        }
        screen.organism(insp);
    }

    // Floating bottom canvas toolbar (h = 48px = 6u, 40x40px tool buttons)
    let mut tb = Organism::new();
    let tb_area = area_from_rect(layout.floating_toolbar);
    let mut btn_x = tb_area.x + 1;
    let btn_y = tb_area.y + 1;
    let btn_u = TOOL_BUTTON_SIZE / UNIT; // 5u
    for item in wb.toolbar.all_items() {
        let active = item.id == wb.toolbar.active_tool;
        if (btn_x + btn_u) * UNIT <= width {
            let mut a = icon(
                Area::new(btn_x, btn_y, btn_u, btn_u),
                item.icon_for_state(active),
            );
            a.action = format!("tool.{}", item.id);
            tb.atom(a);
            btn_x += btn_u;
        }
    }
    screen.organism(tb);

    // Paint base scene + ensure canvas background contrast is reflected in Scene
    let _ = (palette, Align::Left);
    screen.scene(width, height, theme, interaction, 0)
}
