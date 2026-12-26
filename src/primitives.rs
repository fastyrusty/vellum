//! The 12 domain-agnostic headless panel primitives defined in docs/DESIGN_CONTRACT.md.

use crate::field_math::{ScrubState, eval_math, step_for_modifiers};
use crate::geometry::{
    LEFT_DOCK_DEFAULT_W, RIGHT_DOCK_DEFAULT_W, WorkbenchLayout,
};
use ui8kit::{Modifiers, Rect, Skin, Theme, ThemeMode};

// 1. Workbench
#[derive(Debug, Clone)]
pub struct Workbench {
    pub title: String,
    pub skin: Skin,
    pub theme_mode: ThemeMode,
    pub system_dark: bool,
    pub left_dock_width: i32,
    pub right_dock_width: i32,
    pub left_dock_open: bool,
    pub right_dock_open: bool,
    pub zoom_percent: i32,
    pub toolbar: Toolbar,
    pub pages: PageList,
    pub layers: LayerTree,
    pub primary_action: Option<(String, String)>,
    pub status_badge: Option<String>,
    pub layers_scroll: i32,
    pub inspector_scroll: i32,
    pub inspector_tabs: Vec<(String, String)>,
    pub active_inspector_tab: String,
    pub show_alignment_bar: bool,
    pub inspector: Vec<PropertySection>,
    pub active_popover: Option<Popover>,
    pub top_menus: Vec<TopMenu>,
    pub open_top_menu: Option<String>,
    pub context_menu: Option<PopupMenu>,
    pub can_undo: bool,
    pub can_redo: bool,
    pub focused_field: Option<String>,
    pub focused_field_text: String,
    pub focused_field_caret: usize,
    pub focused_field_selection: Option<(usize, usize)>,
    pub active_splitter: Option<String>,
}

impl Default for Workbench {
    fn default() -> Self {
        Self::new("Vellum")
    }
}

impl Workbench {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            skin: Skin::Default,
            theme_mode: ThemeMode::System,
            system_dark: false,
            left_dock_width: LEFT_DOCK_DEFAULT_W,
            right_dock_width: RIGHT_DOCK_DEFAULT_W,
            left_dock_open: true,
            right_dock_open: true,
            zoom_percent: 100,
            toolbar: Toolbar::default(),
            pages: PageList::default(),
            layers: LayerTree::default(),
            primary_action: None,
            status_badge: None,
            layers_scroll: 0,
            inspector_scroll: 0,
            inspector_tabs: Vec::new(),
            active_inspector_tab: "design".into(),
            show_alignment_bar: false,
            inspector: Vec::new(),
            active_popover: None,
            top_menus: Vec::new(),
            open_top_menu: None,
            context_menu: None,
            can_undo: false,
            can_redo: false,
            focused_field: None,
            focused_field_text: String::new(),
            focused_field_caret: 0,
            focused_field_selection: None,
            active_splitter: None,
        }
    }

    pub fn resolved_theme(&self) -> Theme {
        Theme::resolve(self.skin, self.theme_mode, self.system_dark)
    }

    pub fn cycle_theme_mode(&mut self) {
        self.theme_mode = self.theme_mode.next();
    }

    pub fn close_menus(&mut self) {
        self.open_top_menu = None;
        self.context_menu = None;
    }

    pub fn layout(&self, width: i32, height: i32) -> WorkbenchLayout {
        WorkbenchLayout::compute(
            width,
            height,
            self.left_dock_width,
            self.right_dock_width,
            self.left_dock_open,
            self.right_dock_open,
            self.toolbar.total_items(),
        )
    }
}

// 2. Toolbar (fixed floating bottom canvas toolbar)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolItem {
    pub id: String,
    pub label: String,
    pub icon: String,
    pub active_icon: Option<String>,
    pub shortcut: Option<String>,
}

impl ToolItem {
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        icon: impl Into<String>,
    ) -> Self {
        let icon_str = icon.into();
        let active_icon = Some(format!("{icon_str}-fill"));
        Self {
            id: id.into(),
            label: label.into(),
            icon: icon_str,
            active_icon,
            shortcut: None,
        }
    }

    pub fn shortcut(mut self, key: impl Into<String>) -> Self {
        self.shortcut = Some(key.into());
        self
    }

    pub fn icon_for_state(&self, active: bool) -> &str {
        if active {
            self.active_icon.as_deref().unwrap_or(self.icon.as_str())
        } else {
            self.icon.as_str()
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ToolGroup {
    pub id: String,
    pub items: Vec<ToolItem>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Toolbar {
    pub groups: Vec<ToolGroup>,
    pub active_tool: String,
}

impl Toolbar {
    pub fn add_group(&mut self, id: impl Into<String>, items: Vec<ToolItem>) {
        if self.active_tool.is_empty()
            && let Some(first) = items.first()
        {
            self.active_tool = first.id.clone();
        }
        self.groups.push(ToolGroup {
            id: id.into(),
            items,
        });
    }

    pub fn select(&mut self, tool_id: &str) -> bool {
        let exists = self
            .groups
            .iter()
            .flat_map(|g| g.items.iter())
            .any(|i| i.id == tool_id);
        if exists {
            self.active_tool = tool_id.to_string();
        }
        exists
    }

    pub fn all_items(&self) -> Vec<&ToolItem> {
        self.groups.iter().flat_map(|g| g.items.iter()).collect()
    }

    pub fn total_items(&self) -> usize {
        self.groups.iter().map(|g| g.items.len()).sum()
    }
}

// 3. PageList
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageItem {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PageList {
    pub items: Vec<PageItem>,
    pub active_id: Option<String>,
    pub collapsed: bool,
}

impl PageList {
    pub fn add(&mut self, id: impl Into<String>, name: impl Into<String>) {
        let id = id.into();
        if self.active_id.is_none() {
            self.active_id = Some(id.clone());
        }
        self.items.push(PageItem {
            id,
            name: name.into(),
        });
    }

    pub fn select(&mut self, id: &str) -> bool {
        if self.items.iter().any(|p| p.id == id) {
            self.active_id = Some(id.to_string());
            true
        } else {
            false
        }
    }

    pub fn rename(&mut self, id: &str, new_name: impl Into<String>) -> bool {
        if let Some(p) = self.items.iter_mut().find(|p| p.id == id) {
            p.name = new_name.into();
            true
        } else {
            false
        }
    }

    pub fn reorder(&mut self, from: usize, to: usize) -> bool {
        if from >= self.items.len() || to >= self.items.len() {
            return false;
        }
        let item = self.items.remove(from);
        self.items.insert(to, item);
        true
    }
}

// 4. LayerTree
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerNode {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub depth: usize,
    pub expandable: bool,
    pub expanded: bool,
    pub visible: bool,
    pub locked: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LayerTree {
    pub nodes: Vec<LayerNode>,
    pub selected: Vec<String>,
    pub anchor_id: Option<String>,
}

impl LayerTree {
    pub fn push(&mut self, node: LayerNode) {
        self.nodes.push(node);
    }

    pub fn is_selected(&self, id: &str) -> bool {
        self.selected.iter().any(|s| s == id)
    }

    pub fn select_single(&mut self, id: &str) -> bool {
        if !self.nodes.iter().any(|n| n.id == id) {
            return false;
        }
        self.selected.clear();
        self.selected.push(id.to_string());
        self.anchor_id = Some(id.to_string());
        true
    }

    pub fn select_range_to(&mut self, id: &str) -> bool {
        let Some(target_idx) = self.nodes.iter().position(|n| n.id == id) else {
            return false;
        };
        let anchor_idx = self
            .anchor_id
            .as_deref()
            .and_then(|a| self.nodes.iter().position(|n| n.id == a))
            .unwrap_or(target_idx);
        let (lo, hi) = if anchor_idx <= target_idx {
            (anchor_idx, target_idx)
        } else {
            (target_idx, anchor_idx)
        };
        self.selected = self.nodes[lo..=hi].iter().map(|n| n.id.clone()).collect();
        true
    }

    pub fn toggle_visibility(&mut self, id: &str) -> Option<bool> {
        let node = self.nodes.iter_mut().find(|n| n.id == id)?;
        node.visible = !node.visible;
        Some(node.visible)
    }

    pub fn toggle_lock(&mut self, id: &str) -> Option<bool> {
        let node = self.nodes.iter_mut().find(|n| n.id == id)?;
        node.locked = !node.locked;
        Some(node.locked)
    }

    pub fn rename(&mut self, id: &str, name: impl Into<String>) -> bool {
        if let Some(node) = self.nodes.iter_mut().find(|n| n.id == id) {
            node.name = name.into();
            true
        } else {
            false
        }
    }

    /// Handle Up/Down/Left/Right keyboard navigation with optional Shift range select.
    pub fn handle_key(&mut self, key: &str, shift: bool) -> bool {
        if self.nodes.is_empty() {
            return false;
        }
        let current_idx = self
            .selected
            .last()
            .and_then(|id| self.nodes.iter().position(|n| &n.id == id))
            .unwrap_or(0);
        match key {
            "ArrowDown" => {
                let next = (current_idx + 1).min(self.nodes.len() - 1);
                let next_id = self.nodes[next].id.clone();
                if shift {
                    self.select_range_to(&next_id)
                } else {
                    self.select_single(&next_id)
                }
            }
            "ArrowUp" => {
                let prev = current_idx.saturating_sub(1);
                let prev_id = self.nodes[prev].id.clone();
                if shift {
                    self.select_range_to(&prev_id)
                } else {
                    self.select_single(&prev_id)
                }
            }
            "ArrowRight" => {
                if self.nodes[current_idx].expandable {
                    self.nodes[current_idx].expanded = true;
                    return true;
                }
                false
            }
            "ArrowLeft" => {
                if self.nodes[current_idx].expandable {
                    self.nodes[current_idx].expanded = false;
                    return true;
                }
                false
            }
            _ => false,
        }
    }
}

// 5. PropertySection & 6. PropertyList
#[derive(Debug, Clone, PartialEq)]
pub enum PropertyValue<T> {
    Value(T),
    Mixed,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PropertyRow {
    NumberPair {
        left: NumberField,
        right: NumberField,
    },
    NumberSingle(NumberField),
    Segmented {
        label: String,
        control: SegmentedControl,
    },
    Fills(FillPicker),
    Font(FontPicker),
    Readout {
        value: String,
        action_id: String,
        action_label: String,
    },
    Toggle {
        id: String,
        label: String,
        value: bool,
    },
    Dropdown {
        id: String,
        label: String,
        value: String,
    },
    ActionButton {
        id: String,
        label: String,
        primary: bool,
    },
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PropertyList {
    pub rows: Vec<PropertyRow>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PropertySection {
    pub id: String,
    pub title: String,
    pub collapsed: bool,
    pub add_action_id: Option<String>,
    pub list: PropertyList,
}

impl PropertySection {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            collapsed: false,
            add_action_id: None,
            list: PropertyList::default(),
        }
    }

    pub fn with_add_action(mut self, action_id: impl Into<String>) -> Self {
        self.add_action_id = Some(action_id.into());
        self
    }
}

// 7. NumberField (field_math + scrub + wheel)
#[derive(Debug, Clone, PartialEq)]
pub struct NumberField {
    pub id: String,
    pub prefix: String,
    pub unit: String,
    pub value: PropertyValue<f64>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub scrub: Option<ScrubState>,
}

impl NumberField {
    pub fn new(id: impl Into<String>, prefix: impl Into<String>, value: f64) -> Self {
        Self {
            id: id.into(),
            prefix: prefix.into(),
            unit: String::new(),
            value: PropertyValue::Value(value),
            min: None,
            max: None,
            scrub: None,
        }
    }

    pub fn with_bounds(mut self, min: f64, max: f64) -> Self {
        self.min = Some(min);
        self.max = Some(max);
        self
    }

    pub fn with_unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }

    fn clamp(&self, v: f64) -> f64 {
        let mut out = v;
        if let Some(lo) = self.min {
            out = out.max(lo);
        }
        if let Some(hi) = self.max {
            out = out.min(hi);
        }
        out
    }

    pub fn numeric_value(&self) -> Option<f64> {
        match self.value {
            PropertyValue::Value(v) => Some(v),
            PropertyValue::Mixed => None,
        }
    }

    /// Evaluate inline arithmetic (`120+8`, `256/2`, `64*1.5`) and commit.
    pub fn commit_expression(&mut self, expr: &str) -> Option<f64> {
        let raw = eval_math(expr)?;
        let clamped = self.clamp(raw);
        self.value = PropertyValue::Value(clamped);
        Some(clamped)
    }

    pub fn begin_scrub(&mut self, origin_x: f32) {
        let start = self.numeric_value().unwrap_or(0.0);
        self.scrub = Some(ScrubState::begin(origin_x, start));
    }

    pub fn update_scrub(&mut self, current_x: f32, modifiers: Modifiers) -> Option<f64> {
        let state = self.scrub?;
        let val = self.clamp(state.value_at(current_x, modifiers));
        self.value = PropertyValue::Value(val);
        Some(val)
    }

    pub fn end_scrub(&mut self) {
        self.scrub = None;
    }

    pub fn apply_wheel(&mut self, steps: i32, modifiers: Modifiers) -> f64 {
        let base = self.numeric_value().unwrap_or(0.0);
        let step = step_for_modifiers(modifiers);
        let next = self.clamp(base + (steps as f64) * step);
        self.value = PropertyValue::Value(next);
        next
    }

    pub fn formatted(&self) -> String {
        match self.value {
            PropertyValue::Mixed => "Mixed".to_string(),
            PropertyValue::Value(v) => {
                let s = if (v - v.round()).abs() < 0.005 {
                    format!("{}", v.round() as i64)
                } else {
                    format!("{v:.1}")
                };
                if self.unit.is_empty() {
                    s
                } else {
                    format!("{s}{}", self.unit)
                }
            }
        }
    }
}

// 8. SegmentedControl
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentOption {
    pub id: String,
    pub label: String,
    pub icon: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SegmentedControl {
    pub options: Vec<SegmentOption>,
    pub active_id: String,
}

impl SegmentedControl {
    pub fn new(options: Vec<SegmentOption>, active_id: impl Into<String>) -> Self {
        Self {
            options,
            active_id: active_id.into(),
        }
    }

    pub fn select(&mut self, id: &str) -> bool {
        if self.options.iter().any(|o| o.id == id) {
            self.active_id = id.to_string();
            true
        } else {
            false
        }
    }
}

// 9. ColorPicker
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub fn from_hex(hex: &str) -> Option<Self> {
        let s = hex.trim().trim_start_matches('#');
        match s.len() {
            6 => {
                let r = u8::from_str_radix(&s[0..2], 16).ok()?;
                let g = u8::from_str_radix(&s[2..4], 16).ok()?;
                let b = u8::from_str_radix(&s[4..6], 16).ok()?;
                Some(Self::new(r, g, b, 255))
            }
            8 => {
                let r = u8::from_str_radix(&s[0..2], 16).ok()?;
                let g = u8::from_str_radix(&s[2..4], 16).ok()?;
                let b = u8::from_str_radix(&s[4..6], 16).ok()?;
                let a = u8::from_str_radix(&s[6..8], 16).ok()?;
                Some(Self::new(r, g, b, a))
            }
            _ => None,
        }
    }

    pub fn to_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    pub const fn to_rgb_u32(self) -> u32 {
        ((self.r as u32) << 16) | ((self.g as u32) << 8) | (self.b as u32)
    }

    pub fn opacity_percent(self) -> u8 {
        ((self.a as f32 / 255.0) * 100.0).round() as u8
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostColorToken {
    pub name: String,
    pub color: Rgba,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColorPicker {
    pub color: Rgba,
    pub host_tokens: Vec<HostColorToken>,
}

impl ColorPicker {
    pub fn new(color: Rgba) -> Self {
        Self {
            color,
            host_tokens: Vec::new(),
        }
    }

    pub fn set_hex(&mut self, hex: &str) -> bool {
        if let Some(c) = Rgba::from_hex(hex) {
            self.color = c;
            true
        } else {
            false
        }
    }
}

// 10. FillPicker
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FillLayer {
    pub id: String,
    pub color: Rgba,
    pub token_name: Option<String>,
    pub visible: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FillPicker {
    pub layers: Vec<FillLayer>,
}

impl FillPicker {
    pub fn add(&mut self, layer: FillLayer) {
        self.layers.push(layer);
    }

    pub fn toggle(&mut self, id: &str) -> Option<bool> {
        let l = self.layers.iter_mut().find(|l| l.id == id)?;
        l.visible = !l.visible;
        Some(l.visible)
    }

    pub fn remove(&mut self, id: &str) -> bool {
        let before = self.layers.len();
        self.layers.retain(|l| l.id != id);
        self.layers.len() != before
    }
}

// 11. FontPicker
#[derive(Debug, Clone, PartialEq)]
pub struct FontPicker {
    pub family: String,
    pub weight: String,
    pub size: NumberField,
    pub line_height: NumberField,
    pub align: SegmentedControl,
}

impl Default for FontPicker {
    fn default() -> Self {
        Self {
            family: "Open Sans".into(),
            weight: "Regular".into(),
            size: NumberField::new("font.size", "Sz", 16.0).with_bounds(8.0, 256.0),
            line_height: NumberField::new("font.lh", "LH", 24.0).with_bounds(8.0, 320.0),
            align: SegmentedControl::new(
                vec![
                    SegmentOption {
                        id: "left".into(),
                        label: "Left".into(),
                        icon: Some("text-align-left".into()),
                    },
                    SegmentOption {
                        id: "center".into(),
                        label: "Center".into(),
                        icon: Some("text-align-center".into()),
                    },
                    SegmentOption {
                        id: "right".into(),
                        label: "Right".into(),
                        icon: Some("text-align-right".into()),
                    },
                ],
                "left",
            ),
        }
    }
}

// 12. Popover & ComboMenu
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItem {
    pub id: String,
    pub label: String,
    pub shortcut: Option<String>,
    pub icon: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComboMenu {
    pub items: Vec<MenuItem>,
    pub filter: String,
    pub highlighted: usize,
}

impl ComboMenu {
    pub fn new(items: Vec<MenuItem>) -> Self {
        Self {
            items,
            filter: String::new(),
            highlighted: 0,
        }
    }

    pub fn visible_items(&self) -> Vec<&MenuItem> {
        let q = self.filter.trim().to_ascii_lowercase();
        if q.is_empty() {
            return self.items.iter().collect();
        }
        self.items
            .iter()
            .filter(|i| i.label.to_ascii_lowercase().contains(&q))
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Popover {
    pub id: String,
    pub anchor: Rect,
    pub width: i32,
    pub height: i32,
    pub menu: ComboMenu,
}

impl Popover {
    /// Clamp the popover inside the viewport with an 8 px outer margin.
    pub fn clamped_rect(&self, viewport_w: i32, viewport_h: i32) -> Rect {
        let margin = 8;
        let w = self.width.min((viewport_w - 2 * margin).max(64));
        let h = self.height.min((viewport_h - 2 * margin).max(40));
        let x = self
            .anchor
            .x
            .clamp(margin, (viewport_w - w - margin).max(margin));
        let mut y = self.anchor.y + self.anchor.h + 4;
        if y + h > viewport_h - margin {
            y = (self.anchor.y - h - 4).max(margin);
        }
        Rect { x, y, w, h }
    }
}

// 13. TopBar dropdown menus & right-click context menus (domain-agnostic)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuEntry {
    pub id: String,
    pub label: String,
    pub shortcut: Option<String>,
    pub separator_before: bool,
    pub danger: bool,
    pub disabled: bool,
}

impl MenuEntry {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            shortcut: None,
            separator_before: false,
            danger: false,
            disabled: false,
        }
    }

    pub fn shortcut(mut self, key: impl Into<String>) -> Self {
        self.shortcut = Some(key.into());
        self
    }

    pub fn separator(mut self) -> Self {
        self.separator_before = true;
        self
    }

    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopMenu {
    pub id: String,
    pub label: String,
    pub entries: Vec<MenuEntry>,
}

impl TopMenu {
    pub fn new(id: impl Into<String>, label: impl Into<String>, entries: Vec<MenuEntry>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            entries,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PopupMenu {
    pub x: i32,
    pub y: i32,
    pub entries: Vec<MenuEntry>,
}

impl PopupMenu {
    pub fn new(x: i32, y: i32, entries: Vec<MenuEntry>) -> Self {
        Self { x, y, entries }
    }
}
