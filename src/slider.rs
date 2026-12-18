use gpui::prelude::FluentBuilder as _;
use gpui::{
    App, ElementId, Entity, IntoElement, ParentElement as _, RenderOnce, SharedString,
    StyleRefinement, Styled, Window, div, px, relative,
};
use gpui_base::slider::SliderState;
use gpui_base::{SliderIndicator, SliderTrack, StyledExt as _};

use super::motion;
use crate::theme::{ActiveTheme as _, radius};

/// A bar dragged, clicked or stepped with the arrow keys to pick a number or a range.
#[derive(IntoElement)]
pub struct Slider {
    state: Entity<SliderState>,
    disabled: bool,
    accessible: Option<SharedString>,
    style: StyleRefinement,
}

impl Slider {
    pub fn new(state: &Entity<SliderState>) -> Self {
        Self {
            state: state.clone(),
            disabled: false,
            accessible: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn accessible(mut self, name: impl Into<SharedString>) -> Self {
        self.accessible = Some(name.into());
        self
    }
}

impl Styled for Slider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = cx.theme().colors;
        let id = self.state.entity_id();
        let focus = window
            .use_keyed_state(("slider-focus", id), cx, |_, cx| {
                cx.focus_handle().tab_stop(true)
            })
            .read(cx)
            .clone();
        let ring = !self.disabled && focus.is_focused(window) && window.last_input_was_keyboard();
        let border = motion::animate(
            ElementId::from(("slider-border", id)),
            if ring { c.accent } else { c.border },
            window,
            cx,
        );
        let state = self.state.read(cx);
        let filled = state.percentage();
        let range = state.value().is_range();
        let fill = div()
            .absolute()
            .left(relative(filled.start))
            .top_0()
            .bottom_0()
            .w(relative(filled.end - filled.start))
            .bg(c.accent.opacity(0.22))
            .border_color(c.accent)
            .border_r_2()
            .when(range, |d| d.border_l_2());
        gpui_base::Slider::new(&self.state)
            .w_full()
            .disabled(self.disabled)
            .when(!self.disabled, |s| s.track_focus(&focus))
            .when_some(self.accessible, |s, name| s.accessibility_label(name))
            .when(self.disabled, |s| s.opacity(0.5))
            .child(
                SliderTrack::new(&self.state)
                    .disabled(self.disabled)
                    .w_full()
                    .h(px(30.))
                    .when(!self.disabled, |t| t.cursor_ew_resize())
                    .child(
                        SliderIndicator::new(&self.state)
                            .relative()
                            .size_full()
                            .rounded(radius::MD)
                            .border_1()
                            .border_color(border)
                            .bg(c.panel)
                            .overflow_hidden()
                            .child(fill),
                    ),
            )
            .refine_style(&self.style)
    }
}
