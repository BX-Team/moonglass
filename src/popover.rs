use gpui::{
    Anchor, AnyElement, App, Div, ElementId, Entity, IntoElement, ParentElement as _, Pixels,
    RenderOnce, StyleRefinement, Styled, Window, px,
};
use gpui_base::{PopoverState, Selectable, StyledExt as _};

use super::{UiText as _, motion, v_flex};
use crate::theme::{ActiveTheme as _, Elevation, radius};

/// The raised card that menus and popovers draw their content on.
pub(crate) fn card(cx: &App) -> Div {
    let theme = cx.theme();
    v_flex()
        .ui_text(cx)
        .rounded(radius::MD)
        .border_1()
        .border_color(theme.colors.border)
        .bg(theme.colors.panel)
        .shadow(theme.shadow(Elevation::Popover))
}

type Content = Box<dyn FnOnce(&Entity<PopoverState>, &mut Window, &mut App) -> AnyElement>;

/// A button that opens a card with any content; styles set on it go to the card.
#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    base: gpui_base::Popover,
    anchor: Anchor,
    style: StyleRefinement,
    content: Content,
}

impl Popover {
    /// `content` is built while the popover is open and can dismiss it through its state.
    pub fn new<E: IntoElement>(
        id: impl Into<ElementId>,
        trigger: impl Selectable + IntoElement + 'static,
        content: impl FnOnce(&Entity<PopoverState>, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        let id = id.into();
        Self {
            base: gpui_base::Popover::new(id.clone())
                .offset(px(6.))
                .trigger(trigger),
            id,
            anchor: Anchor::TopLeft,
            style: StyleRefinement::default(),
            content: Box::new(move |state, window, cx| {
                content(state, window, cx).into_any_element()
            }),
        }
    }

    /// The card's corner that sits at the trigger; a bottom one opens it upwards.
    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    /// The gap between the trigger and the card.
    pub fn offset(mut self, offset: Pixels) -> Self {
        self.base = self.base.offset(offset);
        self
    }
}

impl Styled for Popover {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Popover {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let (id, style, content) = (self.id, self.style, self.content);
        let upwards = matches!(
            self.anchor,
            Anchor::BottomLeft | Anchor::BottomCenter | Anchor::BottomRight
        );
        self.base.anchor(self.anchor).content(move |_, window, cx| {
            let state = cx.entity();
            let content = content(&state, window, cx);
            let card = card(cx).p(px(12.)).child(content).refine_style(&style);
            let rise = if upwards { 6. } else { -6. };
            motion::enter((id, "popover-in"), card, rise, window, cx)
        })
    }
}
