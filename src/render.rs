//! Portable UI8Kit Scene builder for Vellum Workbench with full surface separation,
//! blueprint canvas grid, elevated floating bottom toolbar, and host canvas overlay hook.

use crate::geometry::TOOL_BUTTON_SIZE;
use crate::primitives::{PropertyRow, Workbench};
use crate::theme::CanvasPalette;
use ui8kit::{Align, Draw, Face, Interaction, Rect, Role, Scene, ThemeMode};

fn quad(fill: u32, opacity: f32, edge: u32, line: i32, radius: i32) -> Draw {
    Draw::Quad {
        color: fill,
        opacity,
        edge,
        line,
        radius,
    }
}

fn label(value: impl Into<String>, color: u32, face: Face, align: Align) -> Draw {
    Draw::Text {
        color,
        value: value.into(),
        face,
        align,
    }
}

/// Build a `ui8kit::Scene` for the workbench chrome without a custom canvas overlay.
pub fn build_workbench_scene(
    wb: &Workbench,
    width: i32,
    height: i32,
    interaction: &Interaction,
) -> Scene {
    build_workbench_scene_with_canvas(wb, width, height, interaction, |_, _, _| {})
}

/// Build a `ui8kit::Scene` for the workbench chrome and invoke `paint_canvas`
/// to draw host-specific content inside `layout.canvas` beneath the floating toolbar.
fn format_focused_field_value(text: &str, caret: usize) -> String {
    let mut out = String::with_capacity(text.len() + 1);
    let len = text.chars().count();
    let pos = caret.min(len);
    for (idx, ch) in text.chars().enumerate() {
        if idx == pos {
            out.push('|');
        }
        out.push(ch);
    }
    if pos == len {
        out.push('|');
    }
    out
}

pub fn build_workbench_scene_with_canvas<F>(
    wb: &Workbench,
    width: i32,
    height: i32,
    interaction: &Interaction,
    paint_canvas: F,
) -> Scene
where
    F: FnOnce(&mut Scene, Rect, &CanvasPalette),
{
    let theme = wb.resolved_theme();
    let is_dark = matches!(theme.mode, ui8kit::Mode::Dark);
    let palette = CanvasPalette::from_theme(theme);
    let layout = wb.layout(width, height);
    let input_bg = theme.color(Role::Muted);
    let active_row_bg = theme.color(Role::Accent);

    let mut scene = Scene::new(width, height);

    // 1. Canvas backdrop + 64px blueprint grid (~27 Quads instead of ~1,800 1x1 minor dots)
    scene.push(
        layout.canvas,
        quad(palette.canvas_bg, 1.0, palette.canvas_bg, 0, 0),
    );
    let cx0 = layout.canvas.x;
    let cy0 = layout.canvas.y;
    let cx1 = cx0 + layout.canvas.w;
    let cy1 = cy0 + layout.canvas.h;
    let mut gx = cx0 + 64;
    while gx < cx1 {
        scene.push(
            Rect {
                x: gx,
                y: cy0,
                w: 1,
                h: layout.canvas.h,
            },
            quad(palette.canvas_grid_major, 0.55, palette.canvas_grid_major, 0, 0),
        );
        gx += 64;
    }
    let mut gy = cy0 + 64;
    while gy < cy1 {
        scene.push(
            Rect {
                x: cx0,
                y: gy,
                w: layout.canvas.w,
                h: 1,
            },
            quad(palette.canvas_grid_major, 0.55, palette.canvas_grid_major, 0, 0),
        );
        gy += 64;
    }

    // Host canvas scene overlay (nodes, selection handles, guides)
    paint_canvas(&mut scene, layout.canvas, &palette);

    // 2. Top Bar (h = 40px, 1px bottom border)
    scene.push(
        layout.top_bar,
        quad(palette.panel_surface, 1.0, palette.panel_surface, 0, 0),
    );
    scene.push(
        Rect {
            x: 0,
            y: layout.top_bar.h - 1,
            w: layout.top_bar.w,
            h: 1,
        },
        quad(palette.panel_border, 1.0, palette.panel_border, 0, 0),
    );
    let title_w = if !wb.top_menus.is_empty() {
        116
    } else if wb.primary_action.is_some() {
        112
    } else {
        200
    };
    let title_rect = Rect {
        x: 16,
        y: 8,
        w: title_w,
        h: 24,
    };
    scene.push(
        title_rect,
        label(&wb.title, palette.panel_text, Face::Label, Align::Left),
    );
    scene.push_hit(title_rect, "wb.home");

    let mut top_cursor_x = title_rect.x + title_rect.w + 8;
    let mut open_dropdown: Option<(i32, i32, &[crate::primitives::MenuEntry])> = None;
    for menu in &wb.top_menus {
        let mw = ((menu.label.len() as i32) * 7 + 16).clamp(44, 112);
        let mrect = Rect {
            x: top_cursor_x,
            y: 6,
            w: mw,
            h: 28,
        };
        let hit_id = format!("menu.top.{}", menu.id);
        let is_open = wb.open_top_menu.as_deref() == Some(menu.id.as_str());
        let is_hover = interaction.hover == hit_id;
        if is_open || is_hover {
            let bg = if is_open { active_row_bg } else { input_bg };
            scene.push(mrect, quad(bg, 1.0, palette.panel_border, 1, 6));
        }
        scene.push(
            mrect,
            label(menu.label.clone(), palette.panel_text, Face::Caption, Align::Center),
        );
        scene.push_hit(mrect, hit_id);
        if is_open {
            open_dropdown = Some((mrect.x, layout.top_bar.h + 4, menu.entries.as_slice()));
        }
        top_cursor_x += mw + 4;
    }

    // Undo / Redo buttons in TopBar
    let undo_rect = Rect {
        x: (top_cursor_x + 4).max(136),
        y: 6,
        w: 28,
        h: 28,
    };
    scene.push(undo_rect, quad(input_bg, 1.0, palette.panel_border, 1, 6));
    scene.push(
        undo_rect,
        label(
            "<",
            if wb.can_undo { palette.panel_text } else { palette.panel_muted },
            Face::Caption,
            Align::Center,
        ),
    );
    if wb.can_undo {
        scene.push_hit(undo_rect, "wb.undo");
    }

    let redo_rect = Rect {
        x: undo_rect.x + 32,
        y: 6,
        w: 28,
        h: 28,
    };
    scene.push(redo_rect, quad(input_bg, 1.0, palette.panel_border, 1, 6));
    scene.push(
        redo_rect,
        label(
            ">",
            if wb.can_redo { palette.panel_text } else { palette.panel_muted },
            Face::Caption,
            Align::Center,
        ),
    );
    if wb.can_redo {
        scene.push_hit(redo_rect, "wb.redo");
    }

    if let Some((action_id, action_label)) = &wb.primary_action {
        let btn_w = ((action_label.len() as i32) * 7 + 20).clamp(76, 136);
        let btn_rect = Rect {
            x: redo_rect.x + 36,
            y: 6,
            w: btn_w,
            h: 28,
        };
        scene.push(btn_rect, quad(input_bg, 1.0, palette.panel_border, 1, 6));
        scene.push(
            btn_rect,
            label(action_label.clone(), palette.panel_text, Face::Caption, Align::Center),
        );
        scene.push_hit(btn_rect, action_id.clone());
    }

    // Optional TopBar status badge (e.g. missing fonts indicator), strictly single-line
    if let Some(badge) = &wb.status_badge {
        let single_line = badge.lines().next().unwrap_or("").trim();
        let badge_w = ((single_line.chars().count() as i32) * 7 + 20).clamp(112, 260);
        let max_chars = ((badge_w - 16) / 7).max(6) as usize;
        let display_badge = if single_line.chars().count() > max_chars {
            let cut: String = single_line.chars().take(max_chars.saturating_sub(1)).collect();
            format!("{cut}…")
        } else {
            single_line.to_string()
        };
        let badge_rect = Rect {
            x: (width - 176 - badge_w).max(244),
            y: 6,
            w: badge_w,
            h: 28,
        };
        if is_dark {
            scene.push(badge_rect, quad(0xF59E0B, 0.16, 0xB45309, 1, 6));
            scene.push(
                badge_rect,
                label(display_badge, 0xFCD34D, Face::Caption, Align::Center),
            );
        } else {
            scene.push(badge_rect, quad(0xFEF3C7, 1.0, 0xF59E0B, 1, 6));
            scene.push(
                badge_rect,
                label(display_badge, 0x92400E, Face::Caption, Align::Center),
            );
        }
        scene.push_hit(badge_rect, "wb.status_badge");
    }

    // Zoom pill, ThemeMode button, Settings button
    let zoom_rect = Rect {
        x: width - 168,
        y: 6,
        w: 64,
        h: 28,
    };
    scene.push(zoom_rect, quad(input_bg, 1.0, palette.panel_border, 1, 6));
    scene.push(
        zoom_rect,
        label(
            format!("{}%", wb.zoom_percent),
            palette.panel_text,
            Face::Caption,
            Align::Center,
        ),
    );
    scene.push_hit(zoom_rect, "wb.zoom");

    let theme_rect = Rect {
        x: width - 96,
        y: 6,
        w: 40,
        h: 28,
    };
    scene.push(theme_rect, quad(input_bg, 1.0, palette.panel_border, 1, 6));
    let theme_icon = match wb.theme_mode {
        ThemeMode::System => "monitor",
        ThemeMode::Light => "sun",
        ThemeMode::Dark => "moon",
    };
    scene.push_icon(theme_rect, theme_icon, 16, palette.panel_text);
    scene.push_hit(theme_rect, "wb.theme");

    let settings_rect = Rect {
        x: width - 48,
        y: 6,
        w: 32,
        h: 28,
    };
    scene.push(
        settings_rect,
        quad(input_bg, 1.0, palette.panel_border, 1, 6),
    );
    scene.push_icon(settings_rect, "gear-six", 16, palette.panel_text);
    scene.push_hit(settings_rect, "wb.settings");

    // 3. Left Dock (PageList + LayerTree, 1px right border)
    if let Some(left) = layout.left_dock {
        scene.push(left, quad(palette.panel_surface, 1.0, palette.panel_surface, 0, 0));
        scene.push(
            Rect {
                x: left.x + left.w - 1,
                y: left.y,
                w: 1,
                h: left.h,
            },
            quad(palette.panel_border, 1.0, palette.panel_border, 0, 0),
        );

        let mut y = left.y + 8;
        scene.push(
            Rect {
                x: left.x + 16,
                y,
                w: left.w - 32,
                h: 24,
            },
            label("Pages", palette.panel_muted, Face::Label, Align::Left),
        );
        y += 32;

        for page in &wb.pages.items {
            if y + 32 > height {
                break;
            }
            let row = Rect {
                x: left.x + 8,
                y,
                w: left.w - 16,
                h: 32,
            };
            let is_active = wb.pages.active_id.as_deref() == Some(page.id.as_str());
            if is_active {
                scene.push(row, quad(active_row_bg, 1.0, active_row_bg, 0, 6));
            }
            scene.push(
                Rect {
                    x: row.x + 8,
                    y: row.y,
                    w: row.w - 16,
                    h: row.h,
                },
                label(&page.name, palette.panel_text, Face::Caption, Align::Left),
            );
            scene.push_hit(row, format!("page.{}", page.id));
            y += 32;
        }

        // Section divider
        y += 8;
        scene.push(
            Rect {
                x: left.x,
                y,
                w: left.w - 1,
                h: 1,
            },
            quad(palette.panel_border, 1.0, palette.panel_border, 0, 0),
        );
        y += 8;

        scene.push(
            Rect {
                x: left.x + 16,
                y,
                w: left.w - 32,
                h: 24,
            },
            label("Layers", palette.panel_muted, Face::Label, Align::Left),
        );
        y += 32;

        let layers_top = y;
        y -= wb.layers_scroll.max(0);
        for node in &wb.layers.nodes {
            if y + 32 <= layers_top {
                y += 32;
                continue;
            }
            if y + 32 > height {
                break;
            }
            let row = Rect {
                x: left.x + 8,
                y,
                w: left.w - 16,
                h: 32,
            };
            let selected = wb.layers.is_selected(&node.id);
            if selected {
                scene.push(row, quad(active_row_bg, 1.0, palette.primary, 1, 6));
            }
            let indent = ((node.depth as i32) * 12).min(96);
            let chev_rect = Rect {
                x: row.x + 4 + indent,
                y: row.y + 4,
                w: 16,
                h: 24,
            };
            let icon_rect = Rect {
                x: chev_rect.x + 16,
                y: row.y + 4,
                w: 20,
                h: 24,
            };
            let fg = if selected {
                palette.primary
            } else {
                palette.panel_muted
            };
            if node.expandable {
                scene.push(
                    chev_rect,
                    label(
                        if node.expanded { "v" } else { ">" },
                        palette.panel_muted,
                        Face::Caption,
                        Align::Center,
                    ),
                );
            }
            scene.push_icon(icon_rect, &node.icon, 15, fg);
            scene.push(
                Rect {
                    x: icon_rect.x + 24,
                    y: row.y,
                    w: (row.w - 72 - indent).max(24),
                    h: row.h,
                },
                label(&node.name, palette.panel_text, Face::Caption, Align::Left),
            );
            let eye_rect = Rect {
                x: row.x + row.w - 28,
                y: row.y + 4,
                w: 24,
                h: 24,
            };
            let eye_icon = if node.visible { "eye" } else { "eye-slash" };
            scene.push_icon(eye_rect, eye_icon, 14, palette.panel_muted);
            scene.push_hit(row, format!("layer.{}", node.id));
            if node.expandable {
                scene.push_hit(chev_rect, format!("layer_toggle.{}", node.id));
            }
            scene.push_hit(eye_rect, format!("layer_eye.{}", node.id));
            y += 32;
        }

        // Left dock resize splitter (8px hit zone centered on right seam)
        let left_split_hit = Rect {
            x: (left.x + left.w - 4).max(0),
            y: left.y,
            w: 8,
            h: left.h,
        };
        let left_split_drag = wb.active_splitter.as_deref() == Some("split.layers");
        if left_split_drag || interaction.hover == "split.layers" {
            let alpha = if left_split_drag { 1.0 } else { 0.75 };
            scene.push(
                Rect {
                    x: left.x + left.w - 1,
                    y: left.y,
                    w: 2,
                    h: left.h,
                },
                quad(0x3B82F6, alpha, 0x3B82F6, 0, 0),
            );
        }
        scene.push_hit(left_split_hit, "split.layers");
    }

    // 4. Right Dock (Inspector, 1px left border)
    if let Some(right) = layout.right_dock {
        scene.push(right, quad(palette.panel_surface, 1.0, palette.panel_surface, 0, 0));
        scene.push(
            Rect {
                x: right.x,
                y: right.y,
                w: 1,
                h: right.h,
            },
            quad(palette.panel_border, 1.0, palette.panel_border, 0, 0),
        );

        let mut y = right.y + 8;
        let inner_w = right.w - 32;

        // Inspector TabBar (32px height, 4px inner pad, 6px active pill radius)
        if !wb.inspector_tabs.is_empty() {
            let tab_bar = Rect {
                x: right.x + 16,
                y,
                w: inner_w,
                h: 32,
            };
            scene.push(tab_bar, quad(input_bg, 1.0, palette.panel_border, 1, 8));
            let count = wb.inspector_tabs.len() as i32;
            let seg_w = ((inner_w - 8) / count.max(1)).max(40);
            for (ti, (tid, tlabel)) in wb.inspector_tabs.iter().enumerate() {
                let seg = Rect {
                    x: tab_bar.x + 4 + (ti as i32) * seg_w,
                    y: tab_bar.y + 4,
                    w: seg_w,
                    h: 24,
                };
                let active = *tid == wb.active_inspector_tab;
                if active {
                    scene.push(
                        seg,
                        quad(palette.panel_surface, 1.0, palette.panel_border, 1, 6),
                    );
                }
                scene.push(
                    seg,
                    label(
                        tlabel.clone(),
                        if active { palette.panel_text } else { palette.panel_muted },
                        Face::Caption,
                        Align::Center,
                    ),
                );
                scene.push_hit(seg, format!("inspector.tab.{tid}"));
            }
            y += 40;
        }

        // AlignmentBar (32px height, 6 alignment icons, 24x24 hit targets)
        if wb.show_alignment_bar && wb.active_inspector_tab == "design" {
            let align_icons = [
                ("align.left", "align-left"),
                ("align.center_h", "align-center-horizontal"),
                ("align.right", "align-right"),
                ("align.top", "align-top"),
                ("align.center_v", "align-center-vertical"),
                ("align.bottom", "align-bottom"),
            ];
            let step = (inner_w - 24) / 5;
            for (ai, (aid, icon_name)) in align_icons.iter().enumerate() {
                let btn = Rect {
                    x: right.x + 16 + (ai as i32) * step,
                    y: y + 4,
                    w: 24,
                    h: 24,
                };
                scene.push(btn, quad(input_bg, 1.0, palette.panel_border, 1, 6));
                scene.push_icon(btn, icon_name, 14, palette.panel_text);
                scene.push_hit(btn, *aid);
            }
            y += 40;
        }

        y -= wb.inspector_scroll.max(0);
        for (idx, section) in wb.inspector.iter().enumerate() {
            if y + 32 > height {
                break;
            }
            if idx > 0 || !wb.inspector_tabs.is_empty() {
                scene.push(
                    Rect {
                        x: right.x + 1,
                        y,
                        w: right.w - 1,
                        h: 1,
                    },
                    quad(palette.panel_border, 1.0, palette.panel_border, 0, 0),
                );
                y += 8;
            }
            scene.push(
                Rect {
                    x: right.x + 16,
                    y,
                    w: right.w - 60,
                    h: 24,
                },
                label(&section.title, palette.panel_text, Face::Label, Align::Left),
            );
            if let Some(add_id) = &section.add_action_id {
                let plus_r = Rect {
                    x: right.x + right.w - 40,
                    y,
                    w: 24,
                    h: 24,
                };
                scene.push(plus_r, quad(input_bg, 1.0, palette.panel_border, 1, 6));
                scene.push_icon(plus_r, "plus", 14, palette.panel_text);
                scene.push_hit(plus_r, add_id.clone());
            }
            y += 32;
            if section.collapsed {
                continue;
            }
            for row in &section.list.rows {
                if y + 36 > height {
                    break;
                }
                match row {
                    PropertyRow::NumberPair {
                        left: lf,
                        right: rf,
                    } => {
                        let col_w = (inner_w - 8) / 2;
                        for (ci, field) in [lf, rf].into_iter().enumerate() {
                            let fx = right.x + 16 + (ci as i32) * (col_w + 8);
                            let box_r = Rect {
                                x: fx,
                                y,
                                w: col_w,
                                h: 28,
                            };
                            let is_focused = wb.focused_field.as_deref() == Some(field.id.as_str());
                            let f_edge = if is_focused { palette.primary } else { palette.panel_border };
                            scene.push(box_r, quad(input_bg, 1.0, f_edge, 1, 6));
                            if is_focused
                                && let Some((a, b)) = wb.focused_field_selection
                                && a != b
                            {
                                scene.push(
                                    Rect { x: fx + 36, y: y + 4, w: (col_w - 42).max(4), h: 20 },
                                    quad(palette.primary, 0.22, palette.primary, 0, 4),
                                );
                            }
                            scene.push(
                                Rect {
                                    x: fx + 8,
                                    y,
                                    w: 28,
                                    h: 28,
                                },
                                label(&field.prefix, palette.panel_muted, Face::Caption, Align::Left),
                            );
                            let val_text = if is_focused {
                                format_focused_field_value(&wb.focused_field_text, wb.focused_field_caret)
                            } else {
                                field.formatted()
                            };
                            scene.push(
                                Rect {
                                    x: fx + 36,
                                    y,
                                    w: col_w - 44,
                                    h: 28,
                                },
                                label(
                                    val_text,
                                    palette.panel_text,
                                    Face::Caption,
                                    Align::Right,
                                ),
                            );
                            scene.push_hit(box_r, format!("field.{}", field.id));
                        }
                        y += 36;
                    }
                    PropertyRow::NumberSingle(field) => {
                        let box_r = Rect {
                            x: right.x + 16,
                            y,
                            w: inner_w,
                            h: 28,
                        };
                        let is_focused = wb.focused_field.as_deref() == Some(field.id.as_str());
                        let f_edge = if is_focused { palette.primary } else { palette.panel_border };
                        scene.push(box_r, quad(input_bg, 1.0, f_edge, 1, 6));
                        if is_focused
                            && let Some((a, b)) = wb.focused_field_selection
                            && a != b
                        {
                            scene.push(
                                Rect { x: box_r.x + 32, y: y + 4, w: (inner_w - 38).max(4), h: 20 },
                                quad(palette.primary, 0.22, palette.primary, 0, 4),
                            );
                        }
                        scene.push(
                            Rect {
                                x: box_r.x + 8,
                                y,
                                w: 24,
                                h: 28,
                            },
                            label(&field.prefix, palette.panel_muted, Face::Caption, Align::Left),
                        );
                        let val_text = if is_focused {
                            format_focused_field_value(&wb.focused_field_text, wb.focused_field_caret)
                        } else {
                            field.formatted()
                        };
                        scene.push(
                            Rect {
                                x: box_r.x + 32,
                                y,
                                w: inner_w - 40,
                                h: 28,
                            },
                            label(
                                val_text,
                                palette.panel_text,
                                Face::Caption,
                                Align::Right,
                            ),
                        );
                        scene.push_hit(box_r, format!("field.{}", field.id));
                        y += 36;
                    }
                    PropertyRow::Segmented { label: lbl, control } => {
                        let box_r = Rect {
                            x: right.x + 16,
                            y,
                            w: inner_w,
                            h: 28,
                        };
                        scene.push(box_r, quad(input_bg, 1.0, palette.panel_border, 1, 6));
                        let count = control.options.len().max(1) as i32;
                        let seg_w = ((inner_w - 8) / count).max(24);
                        for (oi, opt) in control.options.iter().enumerate() {
                            let seg = Rect {
                                x: box_r.x + 4 + (oi as i32) * seg_w,
                                y: box_r.y + 4,
                                w: seg_w,
                                h: 20,
                            };
                            let active = opt.id == control.active_id;
                            if active {
                                scene.push(
                                    seg,
                                    quad(palette.panel_surface, 1.0, palette.panel_border, 1, 4),
                                );
                            }
                            scene.push(
                                seg,
                                label(
                                    opt.label.clone(),
                                    if active { palette.panel_text } else { palette.panel_muted },
                                    Face::Caption,
                                    Align::Center,
                                ),
                            );
                            scene.push_hit(seg, format!("seg.{lbl}.{}", opt.id));
                        }
                        y += 36;
                    }
                    PropertyRow::Fills(fills) => {
                        if fills.layers.is_empty() {
                            let box_r = Rect {
                                x: right.x + 16,
                                y,
                                w: inner_w,
                                h: 28,
                            };
                            scene.push(box_r, quad(input_bg, 1.0, palette.panel_border, 1, 6));
                            scene.push(
                                Rect {
                                    x: box_r.x + 8,
                                    y,
                                    w: inner_w - 16,
                                    h: 28,
                                },
                                label("None", palette.panel_muted, Face::Caption, Align::Left),
                            );
                            y += 36;
                        } else {
                            for layer in &fills.layers {
                                if y + 36 > height {
                                    break;
                                }
                                let box_r = Rect {
                                    x: right.x + 16,
                                    y,
                                    w: inner_w,
                                    h: 28,
                                };
                                scene.push(box_r, quad(input_bg, 1.0, palette.panel_border, 1, 6));
                                scene.push(
                                    Rect {
                                        x: box_r.x + 6,
                                        y: box_r.y + 6,
                                        w: 16,
                                        h: 16,
                                    },
                                    quad(layer.color.to_rgb_u32(), 1.0, palette.panel_border, 1, 4),
                                );
                                let name = layer
                                    .token_name
                                    .clone()
                                    .unwrap_or_else(|| layer.color.to_hex());
                                scene.push(
                                    Rect {
                                        x: box_r.x + 28,
                                        y,
                                        w: inner_w - 84,
                                        h: 28,
                                    },
                                    label(name, palette.panel_text, Face::Caption, Align::Left),
                                );
                                let pct = ((layer.color.a as f32 / 255.0) * 100.0).round() as i32;
                                scene.push(
                                    Rect {
                                        x: box_r.x + inner_w - 56,
                                        y,
                                        w: 32,
                                        h: 28,
                                    },
                                    label(format!("{pct}%"), palette.panel_muted, Face::Caption, Align::Right),
                                );
                                scene.push_hit(box_r, format!("fill.{}", layer.id));
                                let eye_r = Rect {
                                    x: box_r.x + inner_w - 22,
                                    y: box_r.y + 4,
                                    w: 20,
                                    h: 20,
                                };
                                scene.push_icon(
                                    eye_r,
                                    if layer.visible { "eye" } else { "eye-slash" },
                                    13,
                                    palette.panel_muted,
                                );
                                scene.push_hit(box_r, format!("fill.{}", layer.id));
                                y += 36;
                            }
                        }
                    }
                    PropertyRow::Font(font) => {
                        let box_r = Rect {
                            x: right.x + 16,
                            y,
                            w: inner_w,
                            h: 28,
                        };
                        scene.push(box_r, quad(input_bg, 1.0, palette.panel_border, 1, 6));
                        scene.push(
                            Rect {
                                x: box_r.x + 8,
                                y,
                                w: inner_w - 64,
                                h: 28,
                            },
                            label(font.family.clone(), palette.panel_text, Face::Caption, Align::Left),
                        );
                        scene.push(
                            Rect {
                                x: box_r.x + inner_w - 56,
                                y,
                                w: 48,
                                h: 28,
                            },
                            label(font.weight.clone(), palette.panel_muted, Face::Caption, Align::Right),
                        );
                        scene.push_hit(box_r, "font.family");
                        y += 36;
                        if y + 36 <= height {
                            let col_w = (inner_w - 8) / 2;
                            for (ci, field) in [&font.size, &font.line_height].into_iter().enumerate() {
                                let fx = right.x + 16 + (ci as i32) * (col_w + 8);
                                let fbox = Rect { x: fx, y, w: col_w, h: 28 };
                                let is_focused = wb.focused_field.as_deref() == Some(field.id.as_str());
                                let f_edge = if is_focused { palette.primary } else { palette.panel_border };
                                scene.push(fbox, quad(input_bg, 1.0, f_edge, 1, 6));
                                if is_focused
                                    && let Some((a, b)) = wb.focused_field_selection
                                    && a != b
                                {
                                    scene.push(
                                        Rect { x: fx + 30, y: y + 4, w: (col_w - 36).max(4), h: 20 },
                                        quad(palette.primary, 0.22, palette.primary, 0, 4),
                                    );
                                }
                                scene.push(
                                    Rect { x: fx + 8, y, w: 22, h: 28 },
                                    label(&field.prefix, palette.panel_muted, Face::Caption, Align::Left),
                                );
                                let val_text = if is_focused {
                                    format_focused_field_value(&wb.focused_field_text, wb.focused_field_caret)
                                } else {
                                    field.formatted()
                                };
                                scene.push(
                                    Rect { x: fx + 30, y, w: col_w - 38, h: 28 },
                                    label(val_text, palette.panel_text, Face::Caption, Align::Right),
                                );
                                scene.push_hit(fbox, format!("field.{}", field.id));
                            }
                            y += 36;
                        }
                    }
                    PropertyRow::Toggle { id, label: lbl, value } => {
                        let row_r = Rect {
                            x: right.x + 16,
                            y,
                            w: inner_w,
                            h: 28,
                        };
                        scene.push(
                            Rect { x: row_r.x, y, w: inner_w - 40, h: 28 },
                            label(lbl.clone(), palette.panel_text, Face::Caption, Align::Left),
                        );
                        let track = Rect {
                            x: row_r.x + inner_w - 32,
                            y: y + 6,
                            w: 32,
                            h: 16,
                        };
                        let track_bg = if *value { palette.selection_stroke } else { input_bg };
                        scene.push(track, quad(track_bg, 1.0, palette.panel_border, 1, 8));
                        let knob_x = if *value { track.x + 18 } else { track.x + 2 };
                        scene.push(
                            Rect { x: knob_x, y: track.y + 2, w: 12, h: 12 },
                            quad(0xffffff, 1.0, palette.panel_border, 0, 6),
                        );
                        scene.push_hit(row_r, format!("toggle.{id}"));
                        y += 36;
                    }
                    PropertyRow::Dropdown { id, label: lbl, value } => {
                        let box_r = Rect {
                            x: right.x + 16,
                            y,
                            w: inner_w,
                            h: 28,
                        };
                        scene.push(box_r, quad(input_bg, 1.0, palette.panel_border, 1, 6));
                        scene.push(
                            Rect { x: box_r.x + 8, y, w: inner_w / 2 - 8, h: 28 },
                            label(lbl.clone(), palette.panel_muted, Face::Caption, Align::Left),
                        );
                        scene.push(
                            Rect { x: box_r.x + inner_w / 2, y, w: inner_w / 2 - 8, h: 28 },
                            label(value.clone(), palette.panel_text, Face::Caption, Align::Right),
                        );
                        scene.push_hit(box_r, format!("dropdown.{id}"));
                        y += 36;
                    }
                    PropertyRow::ActionButton { id, label: lbl, primary } => {
                        let btn_r = Rect {
                            x: right.x + 16,
                            y,
                            w: inner_w,
                            h: 32,
                        };
                        if *primary {
                            scene.push(btn_r, quad(palette.primary, 1.0, palette.primary, 0, 8));
                            scene.push(
                                btn_r,
                                label(lbl.clone(), palette.primary_foreground, Face::Label, Align::Center),
                            );
                        } else {
                            scene.push(btn_r, quad(input_bg, 1.0, palette.panel_border, 1, 8));
                            scene.push(
                                btn_r,
                                label(lbl.clone(), palette.panel_text, Face::Label, Align::Center),
                            );
                        }
                        scene.push_hit(btn_r, id.clone());
                        y += 40;
                    }
                    PropertyRow::Readout {
                        value,
                        action_id,
                        action_label,
                    } => {
                        // Compact Copy action button right-aligned in the section header (28px height, 8px gap)
                        let btn_w = ((action_label.chars().count() as i32) * 7 + 24).clamp(64, 140);
                        let btn_r = Rect {
                            x: right.x + 16 + (inner_w - btn_w).max(0),
                            y: (y - 30).max(right.y + 8),
                            w: btn_w,
                            h: 28,
                        };
                        scene.push(btn_r, quad(input_bg, 1.0, palette.panel_border, 1, 6));
                        scene.push(
                            btn_r,
                            label(
                                action_label.clone(),
                                palette.panel_text,
                                Face::Caption,
                                Align::Center,
                            ),
                        );
                        scene.push_hit(btn_r, action_id.clone());

                        // Clipped multi-line code readout block (min-height >= 240px, 8px gap below header)
                        let code_y = y + 4;
                        let avail_h = (right.y + right.h - code_y - 16).max(240);
                        let box_r = Rect {
                            x: right.x + 16,
                            y: code_y,
                            w: inner_w,
                            h: avail_h,
                        };
                        scene.push(box_r, quad(input_bg, 1.0, palette.panel_border, 1, 6));
                        let line_h = 16;
                        let max_lines = ((avail_h - 16) / line_h).max(1) as usize;
                        let max_chars = ((inner_w - 16) / 7).max(8) as usize;
                        for (idx, raw_line) in value.lines().take(max_lines).enumerate() {
                            let clipped = if raw_line.chars().count() > max_chars {
                                let cut: String = raw_line.chars().take(max_chars.saturating_sub(1)).collect();
                                format!("{cut}…")
                            } else {
                                raw_line.to_string()
                            };
                            scene.push(
                                Rect {
                                    x: box_r.x + 8,
                                    y: box_r.y + 8 + (idx as i32) * line_h,
                                    w: (inner_w - 16).max(8),
                                    h: line_h,
                                },
                                label(clipped, palette.panel_text, Face::Caption, Align::Left),
                            );
                        }
                        y = code_y + avail_h + 8;
                    }
                }
            }
        }
    }

    if let Some(right) = layout.right_dock {
        let right_split_hit = Rect {
            x: (right.x - 4).max(0),
            y: right.y,
            w: 8,
            h: right.h,
        };
        let right_split_drag = wb.active_splitter.as_deref() == Some("split.inspector");
        if right_split_drag || interaction.hover == "split.inspector" {
            let alpha = if right_split_drag { 1.0 } else { 0.75 };
            scene.push(
                Rect {
                    x: (right.x - 1).max(0),
                    y: right.y,
                    w: 2,
                    h: right.h,
                },
                quad(0x3B82F6, alpha, 0x3B82F6, 0, 0),
            );
        }
        scene.push_hit(right_split_hit, "split.inspector");
    }

    // 5. Elevated Floating Bottom Canvas Toolbar (h = 48px, radius = 12px, 40x40px buttons)
    let tb = layout.floating_toolbar;
    // Soft shadow under capsule
    scene.push(
        Rect {
            x: tb.x,
            y: tb.y + 4,
            w: tb.w,
            h: tb.h,
        },
        quad(0x000000, 0.14, 0x000000, 0, 12),
    );
    scene.push(
        tb,
        quad(palette.popover_surface, 1.0, palette.panel_border, 1, 12),
    );
    let mut bx = tb.x + 4;
    let by = tb.y + 4;
    for item in wb.toolbar.all_items() {
        let active = item.id == wb.toolbar.active_tool;
        let btn = Rect {
            x: bx,
            y: by,
            w: TOOL_BUTTON_SIZE,
            h: TOOL_BUTTON_SIZE,
        };
        if active {
            scene.push(btn, quad(palette.primary, 1.0, palette.primary, 0, 8));
        }
        let icon_color = if active {
            palette.primary_foreground
        } else {
            palette.panel_text
        };
        scene.push_icon(btn, item.icon_for_state(active), 18, icon_color);
        scene.push_hit(btn, format!("tool.{}", item.id));
        bx += TOOL_BUTTON_SIZE + 4;
    }

    // 6. TopBar Dropdown Menu & Right-Click Context Menu (highest z-order)
    if let Some((mx, my, entries)) = open_dropdown {
        paint_popup_menu(
            &mut scene,
            mx,
            my,
            entries,
            width,
            height,
            &palette,
            active_row_bg,
            interaction,
        );
    }
    if let Some(ctx) = &wb.context_menu {
        paint_popup_menu(
            &mut scene,
            ctx.x,
            ctx.y,
            &ctx.entries,
            width,
            height,
            &palette,
            active_row_bg,
            interaction,
        );
    }

    scene
}

#[allow(clippy::too_many_arguments)]
fn paint_popup_menu(
    scene: &mut Scene,
    anchor_x: i32,
    anchor_y: i32,
    entries: &[crate::primitives::MenuEntry],
    viewport_w: i32,
    viewport_h: i32,
    palette: &CanvasPalette,
    hover_bg: u32,
    interaction: &Interaction,
) {
    if entries.is_empty() {
        return;
    }
    let row_h = 28;
    let sep_h = 9;
    let pad = 6;
    let menu_w = 224;
    let mut menu_h = pad * 2;
    for (idx, e) in entries.iter().enumerate() {
        if e.separator_before && idx > 0 {
            menu_h += sep_h;
        }
        menu_h += row_h;
    }
    let margin = 8;
    let x = anchor_x.clamp(margin, (viewport_w - menu_w - margin).max(margin));
    let y = anchor_y.clamp(margin, (viewport_h - menu_h - margin).max(margin));
    let box_r = Rect {
        x,
        y,
        w: menu_w,
        h: menu_h,
    };

    // Subtle elevation shadow + surface
    scene.push(
        Rect {
            x: box_r.x,
            y: box_r.y + 4,
            w: box_r.w,
            h: box_r.h,
        },
        quad(0x000000, 0.22, 0x000000, 0, 8),
    );
    scene.push(
        box_r,
        quad(palette.popover_surface, 1.0, palette.panel_border, 1, 8),
    );

    let mut cy = box_r.y + pad;
    for (idx, entry) in entries.iter().enumerate() {
        if entry.separator_before && idx > 0 {
            scene.push(
                Rect {
                    x: box_r.x + 8,
                    y: cy + 4,
                    w: box_r.w - 16,
                    h: 1,
                },
                quad(palette.panel_border, 0.8, palette.panel_border, 0, 0),
            );
            cy += sep_h;
        }
        let row = Rect {
            x: box_r.x + 4,
            y: cy,
            w: box_r.w - 8,
            h: row_h,
        };
        let hit_id = format!("menu.item.{}", entry.id);
        let hovered = !entry.disabled && interaction.hover == hit_id;
        if hovered {
            scene.push(row, quad(hover_bg, 1.0, hover_bg, 0, 6));
        }
        let text_color = if entry.disabled {
            palette.panel_muted
        } else if entry.danger {
            0xDC2626
        } else {
            palette.panel_text
        };
        scene.push(
            Rect {
                x: row.x + 10,
                y: row.y,
                w: row.w - 72,
                h: row.h,
            },
            label(entry.label.clone(), text_color, Face::Caption, Align::Left),
        );
        if let Some(sc) = &entry.shortcut {
            scene.push(
                Rect {
                    x: row.x + row.w - 64,
                    y: row.y,
                    w: 56,
                    h: row.h,
                },
                label(sc.clone(), palette.panel_muted, Face::Caption, Align::Right),
            );
        }
        if !entry.disabled {
            scene.push_hit(row, hit_id);
        }
        cy += row_h;
    }
}

