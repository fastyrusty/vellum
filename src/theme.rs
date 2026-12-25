//! Semantic canvas color tokens derived from ui8kit::Theme (Light & Dark).

use ui8kit::{Mode, Role, Theme};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanvasPalette {
    pub canvas_bg: u32,
    pub canvas_grid_minor: u32,
    pub canvas_grid_major: u32,
    pub selection_stroke: u32,
    pub selection_fill: u32,
    pub guide_stroke: u32,
    pub panel_surface: u32,
    pub panel_border: u32,
    pub panel_text: u32,
    pub panel_muted: u32,
    pub popover_surface: u32,
    pub primary: u32,
    pub primary_foreground: u32,
}

impl CanvasPalette {
    pub fn from_theme(theme: Theme) -> Self {
        let (canvas_bg, grid_minor, grid_major, guide_stroke) = match theme.mode {
            Mode::Light => (0xF1F3F5, 0xE5E7EB, 0xD1D5DB, 0xEC4899),
            Mode::Dark => (0x141518, 0x1E2025, 0x2A2D34, 0xF472B6),
        };
        let primary = theme.color(Role::Primary);
        Self {
            canvas_bg,
            canvas_grid_minor: grid_minor,
            canvas_grid_major: grid_major,
            selection_stroke: 0x2563EB,
            selection_fill: 0x2563EB,
            guide_stroke,
            panel_surface: theme.color(Role::Card),
            panel_border: theme.color(Role::Border),
            panel_text: theme.color(Role::Foreground),
            panel_muted: theme.color(Role::MutedForeground),
            popover_surface: theme.color(Role::Popover),
            primary,
            primary_foreground: theme.color(Role::PrimaryForeground),
        }
    }
}
