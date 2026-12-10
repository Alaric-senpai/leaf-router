//! Single boundary between the adapter and CPUI (D-005).
//!
//! For APIs added after 0.1.3 we define extension traits with a safe fallback.
//! Rust prefers an inherent method over a trait method with the same name, so
//! newer CPUI versions use their real implementation automatically and 0.1.3
//! uses the fallback. This avoids version sniffing and works for future minors.

/// CPUI UI type, re-exported so generated route code can name it without
/// depending on the app's chosen CPUI version directly.
pub use cpui::Ui;

/// Fallback for `Ui::back_pressed`, added in CPUI 0.1.4.
pub trait BackPressedFallback {
    /// Returns `false` on CPUI versions without the inherent method.
    fn back_pressed(&self) -> bool {
        false
    }
}

impl BackPressedFallback for cpui::Ui<'_> {}

/// Fallback for `Ui::forward_pressed`, added in CPUI 0.1.4.
pub trait ForwardPressedFallback {
    /// Returns `false` on CPUI versions without the inherent method.
    fn forward_pressed(&self) -> bool {
        false
    }
}

impl ForwardPressedFallback for cpui::Ui<'_> {}

/// Fallback for `Ui::scroll_offset`, added in CPUI 0.1.4.
pub trait ScrollOffsetFallback {
    /// Returns `0.0` on CPUI versions without the inherent method.
    fn scroll_offset(&self, _area: &cpui::Response) -> f32 {
        0.0
    }
}

impl ScrollOffsetFallback for cpui::Ui<'_> {}

/// Fallback for `set_scroll_offset`, added in CPUI 0.1.4.
pub trait SetScrollOffsetFallback {
    /// No-op on CPUI versions without the inherent method.
    fn set_scroll_offset(&mut self, _area: &cpui::Response, _offset: impl cpui::Length) {}
}

impl SetScrollOffsetFallback for cpui::Ui<'_> {}
