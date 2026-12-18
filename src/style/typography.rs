use gpui::{App, FontWeight, Styled, relative};

use crate::theme::{ActiveTheme as _, text};

pub const W_SEMIBOLD: FontWeight = FontWeight(650.);
pub const W_HEAVY: FontWeight = FontWeight(750.);

/// The window's text style; popovers, dialogs and tooltips paint outside the tree and set it again.
pub trait UiText: Styled + Sized {
    fn ui_text(self, cx: &App) -> Self {
        let theme = cx.theme();
        self.font_family(theme.font.clone())
            .text_size(text::BODY)
            .line_height(relative(1.4))
            .text_color(theme.colors.text)
    }
}

impl<T: Styled> UiText for T {}
