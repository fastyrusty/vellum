//! Strict 8+4 px workbench shell geometry matching docs/DESIGN_CONTRACT.md.

use ui8kit::{Rect, UNIT};

pub const TOP_BAR_H: i32 = 40; // 5u
pub const LEFT_DOCK_DEFAULT_W: i32 = 240; // 30u
pub const LEFT_DOCK_MIN_W: i32 = 200; // 25u
pub const LEFT_DOCK_MAX_W: i32 = 400; // 50u
pub const RIGHT_DOCK_DEFAULT_W: i32 = 280; // 35u
pub const RIGHT_DOCK_MIN_W: i32 = 240; // 30u
pub const RIGHT_DOCK_MAX_W: i32 = 640; // 80u
pub const FLOATING_TOOLBAR_H: i32 = 48; // 6u
pub const FLOATING_TOOLBAR_BOTTOM: i32 = 16; // 2u
pub const TOOL_BUTTON_SIZE: i32 = 40; // 5u
pub const NARROW_BREAKPOINT: i32 = 768;

/// Snap a pixel value to the 8 px layout grid.
pub const fn snap_grid(px: i32) -> i32 {
    let rem = px % UNIT;
    if rem == 0 {
        px
    } else if rem >= UNIT / 2 {
        px + (UNIT - rem)
    } else {
        px - rem
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkbenchLayout {
    pub viewport: Rect,
    pub top_bar: Rect,
    pub left_dock: Option<Rect>,
    pub right_dock: Option<Rect>,
    pub canvas: Rect,
    pub floating_toolbar: Rect,
    pub is_narrow: bool,
}

impl WorkbenchLayout {
    pub fn compute(
        width: i32,
        height: i32,
        left_w: i32,
        right_w: i32,
        left_open: bool,
        right_open: bool,
        toolbar_item_count: usize,
    ) -> Self {
        let width = width.max(320);
        let height = height.max(320);
        let is_narrow = width < NARROW_BREAKPOINT;

        let top_bar = Rect {
            x: 0,
            y: 0,
            w: width,
            h: TOP_BAR_H,
        };
        let body_y = TOP_BAR_H;
        let body_h = (height - TOP_BAR_H).max(0);

        let left_dock = if !is_narrow && left_open {
            let w = snap_grid(left_w.clamp(LEFT_DOCK_MIN_W, LEFT_DOCK_MAX_W));
            Some(Rect {
                x: 0,
                y: body_y,
                w,
                h: body_h,
            })
        } else {
            None
        };

        let right_dock = if !is_narrow && right_open {
            let left_used = left_dock.map_or(0, |r| r.w);
            let max_right = (width - left_used - 240)
                .clamp(RIGHT_DOCK_MIN_W, RIGHT_DOCK_MAX_W);
            let w = snap_grid(right_w.clamp(RIGHT_DOCK_MIN_W, max_right));
            Some(Rect {
                x: width - w,
                y: body_y,
                w,
                h: body_h,
            })
        } else {
            None
        };

        let canvas_x = left_dock.map_or(0, |r| r.w);
        let canvas_r = right_dock.map_or(width, |r| r.x);
        let canvas = Rect {
            x: canvas_x,
            y: body_y,
            w: (canvas_r - canvas_x).max(0),
            h: body_h,
        };

        let items = toolbar_item_count.max(1) as i32;
        // pad: 4 on each side + 40px buttons + 4px inner gap, snapped up to 8px
        let raw_tb_w = 8 + items * TOOL_BUTTON_SIZE + (items - 1) * 4;
        let tb_w = snap_grid(raw_tb_w + 4).min((canvas.w - 16).max(TOOL_BUTTON_SIZE + 8));
        let tb_x = canvas.x + ((canvas.w - tb_w) / 2).max(0);
        let tb_y = (canvas.y + canvas.h - FLOATING_TOOLBAR_H - FLOATING_TOOLBAR_BOTTOM).max(body_y);

        let floating_toolbar = Rect {
            x: tb_x,
            y: tb_y,
            w: tb_w,
            h: FLOATING_TOOLBAR_H,
        };

        Self {
            viewport: Rect {
                x: 0,
                y: 0,
                w: width,
                h: height,
            },
            top_bar,
            left_dock,
            right_dock,
            canvas,
            floating_toolbar,
            is_narrow,
        }
    }
}
