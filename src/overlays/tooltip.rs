use gpui::{
    AnyView, App, AppContext as _, Context, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Window, div, px,
};

use crate::theme::{ActiveTheme as _, radius, text};
use crate::{UiText as _, motion};

struct Tip(SharedString);

impl Render for Tip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = cx.theme().colors;
        let tip = gpui_base::Tooltip::new("tip")
            .ui_text(cx)
            .px(px(8.))
            .py(px(4.))
            .rounded(radius::SM)
            .border_1()
            .border_color(c.border)
            .bg(c.panel)
            .text_size(text::SMALL)
            .child(self.0.clone());
        // gpui puts a tooltip 1 px from the pointer, under the cursor arrow; the gap clears it.
        div()
            .pt(px(18.))
            .pl(px(6.))
            .child(motion::enter("tip-in", tip, 3., window, cx))
    }
}

/// A builder for gpui's `.tooltip(...)` showing one line of text.
pub fn tooltip(text: SharedString) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |_, cx| cx.new(|_| Tip(text.clone())).into()
}
