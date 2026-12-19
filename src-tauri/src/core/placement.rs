//! Monitor/DPI placement math (pure; all outputs in physical pixels).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum ToastCorner {
    TopLeft,
    #[default]
    TopRight,
    BottomLeft,
    BottomRight,
}

/// A monitor work area in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// Toast card max width in DIPs (DESIGN.md).
pub const TOAST_WIDTH_DIP: f64 = 380.0;
/// Toast window height in DIPs: room for 2 stacked cards (each <= 4 lines) + gap.
pub const TOAST_WINDOW_HEIGHT_DIP: f64 = 320.0;
pub const QUICK_INPUT_WIDTH_DIP: f64 = 520.0;
/// Bar (52) + footer strip + shadow room.
pub const QUICK_INPUT_HEIGHT_DIP: f64 = 120.0;

fn clamp_scale(scale: f64) -> f64 {
    if scale.is_finite() { scale.clamp(0.5, 5.0) } else { 1.0 }
}

/// Place the toast window in one of four corners of the work area.
pub fn toast_placement(work: Rect, scale: f64, corner: ToastCorner, margin_pct: f64) -> Placement {
    let scale = clamp_scale(scale);
    let max_w = (work.w as f64 * 0.32).floor();
    let w = (TOAST_WIDTH_DIP * scale).min(max_w).max(1.0).round() as i32;
    let h = (TOAST_WINDOW_HEIGHT_DIP * scale)
        .min(work.h as f64 * 0.6)
        .max(1.0)
        .round() as i32;
    let pct = if margin_pct.is_finite() { margin_pct.clamp(0.0, 10.0) } else { 3.0 };
    let margin = (work.w.min(work.h) as f64 * pct / 100.0).round() as i32;

    let left = work.x + margin;
    let right = work.x + work.w - margin - w;
    let top = work.y + margin;
    let bottom = work.y + work.h - margin - h;
    let (x, y) = match corner {
        ToastCorner::TopLeft => (left, top),
        ToastCorner::TopRight => (right, top),
        ToastCorner::BottomLeft => (left, bottom),
        ToastCorner::BottomRight => (right, bottom),
    };
    Placement { x, y, w, h }
}

/// Center the Quick-Input bar horizontally, near the upper third of the work area.
pub fn quick_input_placement(work: Rect, scale: f64) -> Placement {
    let scale = clamp_scale(scale);
    let w = (QUICK_INPUT_WIDTH_DIP * scale).min(work.w as f64 * 0.9).round() as i32;
    let h = (QUICK_INPUT_HEIGHT_DIP * scale).min(work.h as f64 * 0.5).round() as i32;
    let x = work.x + (work.w - w) / 2;
    let y = work.y + (work.h as f64 * 0.2).round() as i32;
    Placement { x, y, w, h }
}

/// Auto-dismiss duration: `clamp(4000 + len * 35, 4000, 10000)` ms.
pub fn toast_duration_ms(text: &str) -> u64 {
    let len = text.chars().count() as u64;
    (4000 + len.saturating_mul(35)).clamp(4000, 10_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FHD: Rect = Rect { x: 0, y: 0, w: 1920, h: 1040 };

    #[test]
    fn corners_at_100_percent() {
        let p = toast_placement(FHD, 1.0, ToastCorner::TopRight, 3.0);
        let margin = (1040.0_f64 * 0.03).round() as i32; // 31
        assert_eq!(p.w, 380);
        assert_eq!(p.x, 1920 - margin - 380);
        assert_eq!(p.y, margin);
        let p = toast_placement(FHD, 1.0, ToastCorner::BottomLeft, 3.0);
        assert_eq!(p.x, margin);
        assert_eq!(p.y, 1040 - margin - p.h);
    }

    #[test]
    fn scales_with_dpi_and_caps_width() {
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let p = toast_placement(FHD, scale, ToastCorner::TopLeft, 3.0);
            assert!(p.w as f64 <= 1920.0 * 0.32 + 0.5);
        }
        let p = toast_placement(FHD, 1.5, ToastCorner::TopLeft, 0.0);
        assert_eq!(p.w, 570);
        let p = toast_placement(FHD, 2.0, ToastCorner::TopLeft, 0.0);
        assert_eq!(p.w, 614); // capped at 32% of 1920
    }

    #[test]
    fn secondary_monitor_offsets() {
        let second = Rect { x: -2560, y: -200, w: 2560, h: 1400 };
        let p = toast_placement(second, 1.25, ToastCorner::TopRight, 3.0);
        assert!(p.x >= second.x && p.x + p.w <= second.x + second.w);
        assert!(p.y >= second.y);
    }

    #[test]
    fn quick_input_centered_upper_area() {
        let p = quick_input_placement(FHD, 1.0);
        assert_eq!(p.w, 520);
        assert_eq!(p.x, (1920 - 520) / 2);
        assert!(p.y < 1040 / 3);
        let small = Rect { x: 0, y: 0, w: 400, h: 300 };
        assert_eq!(quick_input_placement(small, 1.0).w, 360);
    }

    #[test]
    fn duration_formula() {
        assert_eq!(toast_duration_ms(""), 4000);
        assert_eq!(toast_duration_ms(&"a".repeat(20)), 4700);
        assert_eq!(toast_duration_ms(&"a".repeat(1000)), 10_000);
    }
}
