//! GPUI views, Telegram-inspired components, theming, and layout primitives
//! for `RustGram-Desktop`.

use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px, rgb};
use rustgram_core::CoreHandle;

/// Color tokens for the default Telegram-inspired dark theme.
#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    /// Primary application canvas background (`#0E1621`).
    pub background: u32,
    /// Sidebar / surface background (`#17212B`).
    pub surface: u32,
    /// Telegram brand accent blue (`#2AABEE`).
    pub accent: u32,
    /// Primary text foreground (`#F5F5F5`).
    pub text_primary: u32,
    /// Secondary muted text (`#708499`).
    pub text_muted: u32,
}

impl Default for ThemePalette {
    fn default() -> Self {
        Self {
            background: 0x0E1621,
            surface: 0x17212B,
            accent: 0x2AABEE,
            text_primary: 0xF5F5F5,
            text_muted: 0x708499,
        }
    }
}

/// Root GPUI view mounted inside the main desktop window.
pub struct RootView {
    palette: ThemePalette,
    _core: Option<CoreHandle>,
}

impl RootView {
    /// Creates a new [`RootView`] bound to an optional [`CoreHandle`].
    pub fn new(core: Option<CoreHandle>) -> Self {
        Self {
            palette: ThemePalette::default(),
            _core: core,
        }
    }

    /// Returns the active [`ThemePalette`].
    pub fn palette(&self) -> ThemePalette {
        self.palette
    }
}

impl Render for RootView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(self.palette.background))
            .justify_center()
            .items_center()
            .gap(px(12.0))
            .child(
                div()
                    .px(px(24.0))
                    .py(px(16.0))
                    .rounded(px(12.0))
                    .bg(rgb(self.palette.surface))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_xl()
                            .text_color(rgb(self.palette.accent))
                            .child("RustGram Desktop"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(self.palette.text_muted))
                            .child("GPU-accelerated Telegram client powered by Rust & GPUI"),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_theme_palette_uses_telegram_accent() {
        let palette = ThemePalette::default();
        assert_eq!(palette.accent, 0x2AABEE);
    }
}
