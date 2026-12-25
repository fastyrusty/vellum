use ui8kit::{Interaction, Modifiers, Rect, Theme, ThemeMode};
use vellum::*;

#[test]
fn workbench_layout_enforces_8px_grid_and_narrow_collapse() {
    let desktop = WorkbenchLayout::compute(1440, 900, 240, 280, true, true, 4);
    assert_eq!(desktop.top_bar.h, 40);
    assert_eq!(desktop.left_dock.unwrap().w, 240);
    assert_eq!(desktop.right_dock.unwrap().w, 280);
    assert_eq!(desktop.canvas.x, 240);
    assert_eq!(desktop.canvas.w, 1440 - 240 - 280);
    assert_eq!(desktop.floating_toolbar.h, 48);
    assert_eq!(desktop.floating_toolbar.y + 48 + 16, 900);
    assert!(!desktop.is_narrow);

    let narrow = WorkbenchLayout::compute(640, 720, 240, 280, true, true, 4);
    assert!(narrow.is_narrow);
    assert!(narrow.left_dock.is_none());
    assert!(narrow.right_dock.is_none());
    assert_eq!(narrow.canvas.w, 640);
}

#[test]
fn number_field_supports_field_math_scrub_and_wheel() {
    let mut field = NumberField::new("node.w", "W", 120.0).with_bounds(0.0, 4096.0);
    assert_eq!(field.commit_expression("120+8"), Some(128.0));
    assert_eq!(field.commit_expression("256/2"), Some(128.0));
    assert_eq!(field.commit_expression("64*1.5"), Some(96.0));
    assert_eq!(field.commit_expression("(100-20)/4"), Some(20.0));
    assert_eq!(field.commit_expression("10/0"), None);
    assert_eq!(field.commit_expression("bad"), None);

    // Scrub with Shift = 8 px grid step
    field.begin_scrub(100.0);
    let shift = Modifiers {
        shift: true,
        ..Default::default()
    };
    assert_eq!(field.update_scrub(104.0, shift), Some(36.0)); // +2 steps * 8 = +16
    field.end_scrub();

    // Wheel with Alt = 0.1 precision step
    let alt = Modifiers {
        alt: true,
        ..Default::default()
    };
    let next = field.apply_wheel(5, alt);
    assert!((next - 36.5).abs() < 0.001);
}

#[test]
fn layer_tree_handles_keyboard_navigation_and_shift_range_select() {
    let mut tree = LayerTree::default();
    for (id, name) in [("n1", "Frame"), ("n2", "Rect"), ("n3", "Title")] {
        tree.push(LayerNode {
            id: id.into(),
            name: name.into(),
            icon: "rectangle".into(),
            depth: 0,
            expandable: id == "n1",
            expanded: true,
            visible: true,
            locked: false,
        });
    }
    tree.select_single("n1");
    assert!(tree.handle_key("ArrowDown", true));
    assert!(tree.handle_key("ArrowDown", true));
    assert_eq!(tree.selected, vec!["n1", "n2", "n3"]);

    assert_eq!(tree.toggle_visibility("n2"), Some(false));
    assert_eq!(tree.toggle_lock("n2"), Some(true));
}

#[derive(Default)]
struct CounterHost {
    x: i32,
}

struct MoveX {
    from: i32,
    to: i32,
    key: Option<String>,
}

impl ReversibleAction<CounterHost> for MoveX {
    fn label(&self) -> &str {
        "Move X"
    }
    fn coalesce_key(&self) -> Option<&str> {
        self.key.as_deref()
    }
    fn apply(&self, host: &mut CounterHost) {
        host.x = self.to;
    }
    fn invert(&self, host: &mut CounterHost) {
        host.x = self.from;
    }
    fn merge_with(&mut self, newer: &dyn ReversibleAction<CounterHost>) -> bool {
        let mut probe = CounterHost::default();
        newer.apply(&mut probe);
        self.to = probe.x;
        true
    }
}

#[test]
fn command_registry_and_undo_stack_coalesce_scrubs() {
    let mut host = CounterHost { x: 10 };
    let mut reg = CommandRegistry::<CounterHost>::new();
    reg.register(
        CommandSpec {
            id: CommandId::new("node.nudge"),
            label: "Nudge Right".into(),
            shortcut: Some("ArrowRight".into()),
            category: "Transform".into(),
        },
        |h, payload| {
            if let CommandPayload::Number(dx) = payload {
                h.x += dx as i32;
            }
            vec![CommandEffect::Redraw, CommandEffect::DocumentDirty]
        },
    );
    let effects = reg
        .dispatch(&mut host, &CommandId::new("node.nudge"), CommandPayload::Number(8.0))
        .unwrap();
    assert_eq!(host.x, 18);
    assert_eq!(effects.len(), 2);
    assert_eq!(reg.search("nudge").len(), 1);

    let mut undo = UndoStack::default();
    undo.execute(
        &mut host,
        Box::new(MoveX {
            from: 18,
            to: 26,
            key: Some("scrub.x".into()),
        }),
    );
    undo.execute(
        &mut host,
        Box::new(MoveX {
            from: 26,
            to: 34,
            key: Some("scrub.x".into()),
        }),
    );
    assert_eq!(host.x, 34);
    assert_eq!(undo.undo_len(), 1, "continuous scrub must coalesce");
    assert!(undo.undo(&mut host));
    assert_eq!(host.x, 18);
    assert!(undo.redo(&mut host));
    assert_eq!(host.x, 34);
}

#[test]
fn color_fill_font_and_popover_clamping_work() {
    let mut picker = ColorPicker::new(Rgba::from_hex("#2563EB").unwrap());
    assert_eq!(picker.color.to_hex(), "#2563EB");
    assert_eq!(picker.color.opacity_percent(), 100);
    assert!(picker.set_hex("#0F172A"));
    assert_eq!(picker.color.to_hex(), "#0F172A");

    let mut fills = FillPicker::default();
    fills.add(FillLayer {
        id: "f1".into(),
        color: picker.color,
        token_name: None,
        visible: true,
    });
    assert_eq!(fills.toggle("f1"), Some(false));
    assert!(fills.remove("f1"));

    let pop = Popover {
        id: "cmd".into(),
        anchor: Rect {
            x: 1400,
            y: 880,
            w: 32,
            h: 32,
        },
        width: 240,
        height: 200,
        menu: ComboMenu::new(vec![MenuItem {
            id: "a".into(),
            label: "Align Left".into(),
            shortcut: None,
            icon: Some("align-left".into()),
        }]),
    };
    let clamped = pop.clamped_rect(1440, 900);
    assert!(clamped.x + clamped.w <= 1440 - 8);
    assert!(clamped.y + clamped.h <= 900 - 8);
}

#[test]
fn workbench_scene_captures_in_light_and_dark_modes() {
    let mut wb = Workbench::new("Vellum Demo");
    wb.toolbar.add_group(
        "tools",
        vec![
            ToolItem::new("select", "Select", "cursor").shortcut("V"),
            ToolItem::new("rect", "Rectangle", "rectangle").shortcut("R"),
            ToolItem::new("text", "Text", "text-t").shortcut("T"),
        ],
    );
    wb.pages.add("p1", "Page 1");
    wb.layers.push(LayerNode {
        id: "l1".into(),
        name: "Hero Card".into(),
        icon: "rectangle".into(),
        depth: 0,
        expandable: false,
        expanded: false,
        visible: true,
        locked: false,
    });
    let mut sec = PropertySection::new("transform", "Transform");
    sec.list.rows.push(PropertyRow::NumberPair {
        left: NumberField::new("x", "X", 64.0),
        right: NumberField::new("y", "Y", 48.0),
    });
    wb.inspector.push(sec);

    wb.theme_mode = ThemeMode::Light;
    let light_scene = build_workbench_scene(&wb, 1024, 720, &Interaction::default());
    let light_rgb = ui8kit::iced_backend::capture(light_scene).expect("light capture");

    wb.theme_mode = ThemeMode::Dark;
    let dark_scene = build_workbench_scene(&wb, 1024, 720, &Interaction::default());
    let dark_rgb = ui8kit::iced_backend::capture(dark_scene).expect("dark capture");

    assert_eq!(light_rgb.len(), 1024 * 720 * 3);
    assert_ne!(light_rgb, dark_rgb);
    assert_ne!(
        CanvasPalette::from_theme(Theme::resolve(wb.skin, ThemeMode::Light, false)).canvas_bg,
        CanvasPalette::from_theme(Theme::resolve(wb.skin, ThemeMode::Dark, true)).canvas_bg
    );
}
