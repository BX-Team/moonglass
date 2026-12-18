use gpui::{App, FontWeight, ParentElement as _, SharedString, Styled as _, div, px};

use crate::theme::ActiveTheme as _;

/// An avatar-like square with a few letters.
pub fn tile(text: SharedString, size: f32, radius: f32, cx: &App) -> gpui::Div {
    let c = cx.theme().colors;
    div()
        .size(px(size))
        .flex_none()
        .rounded(px(radius))
        .bg(c.sel)
        .flex()
        .items_center()
        .justify_center()
        .font_weight(FontWeight::EXTRA_BOLD)
        .child(text)
}
