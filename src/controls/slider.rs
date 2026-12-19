use std::cell::Cell;
use std::rc::Rc;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    App, AppContext as _, Axis, DragMoveEvent, ElementId, Empty, Entity, EntityId,
    InteractiveElement as _, IntoElement, MouseButton, MouseDownEvent, ParentElement as _,
    RenderOnce, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled, Window,
    div, px, relative,
};
use gpui_base::slider::SliderState;
use gpui_base::{SliderIndicator, SliderTrack, StyledExt as _};

use crate::motion;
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

struct RangeDrag(EntityId);

/// Lets the mouse drag a range's nearer end; GPUI Base only drags single values by the track.
fn drag_range(
    bar: SliderIndicator,
    state: &Entity<SliderState>,
    window: &mut Window,
    cx: &mut App,
) -> SliderIndicator {
    let id = state.entity_id();
    let from_start = window
        .use_keyed_state(("slider-drag", id), cx, |_, _| Rc::new(Cell::new(false)))
        .read(cx)
        .clone();
    let (pressed, picked) = (state.clone(), from_start.clone());
    bar.on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, _, cx| {
        let state = pressed.read(cx);
        let (bounds, ends) = (state.bounds(), state.percentage());
        let middle = bounds.left() + bounds.size.width * ((ends.start + ends.end) / 2.);
        picked.set(event.position.x < middle);
    })
    .on_drag(RangeDrag(id), |_, _, _, cx| {
        cx.stop_propagation();
        cx.new(|_| Empty)
    })
    .on_drag_move(window.listener_for(
        state,
        move |state, event: &DragMoveEvent<RangeDrag>, window, cx| {
            if event.drag(cx).0 == id {
                let at = event.event.position;
                state.update_value_by_position(Axis::Horizontal, at, from_start.get(), window, cx);
            }
        },
    ))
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
        let start = motion::glide(("slider-start", id), filled.start, window, cx);
        let end = motion::glide(("slider-end", id), filled.end, window, cx);
        let corner = radius::MD - px(1.);
        let fill = div()
            .absolute()
            .left(relative(start))
            .top_0()
            .bottom_0()
            .w(relative(end - start))
            .bg(c.accent.opacity(0.22))
            .border_color(c.accent)
            .border_r_2()
            .when(start <= 0., |d| d.rounded_l(corner))
            .when(end >= 1., |d| d.rounded_r(corner))
            .when(range, |d| d.border_l_2())
            // A line at the very start is too thin to be rounded, so it is the left edge of a wider box.
            .when(end <= 0., |d| {
                d.w(corner * 2.)
                    .bg(gpui::transparent_black())
                    .border_r_0()
                    .border_l_2()
            });
        let bar = SliderIndicator::new(&self.state)
            .relative()
            .size_full()
            .rounded(radius::MD)
            .border_1()
            .border_color(border)
            .bg(c.panel)
            .overflow_hidden()
            .child(fill);
        let bar = if range && !self.disabled {
            drag_range(bar, &self.state, window, cx)
        } else {
            bar
        };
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
                    .child(bar),
            )
            .refine_style(&self.style)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Modifiers, Render, TestAppContext, VisualTestContext, point};

    use super::*;

    struct Page(Entity<SliderState>);

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().w(px(100.)).child(Slider::new(&self.0))
        }
    }

    #[gpui::test]
    fn the_mouse_drags_either_end_of_a_range(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let state = cx.new(|_| SliderState::new().max(100.).default_value(20. ..80.));
        let (_, cx) = cx.add_window_view(|window, cx| {
            let page = cx.new(|cx| {
                cx.observe(&state, |_, _, cx| cx.notify()).detach();
                Page(state.clone())
            });
            gpui_base::Root::new(page, window, cx)
        });
        cx.run_until_parked();
        let drag = |from: f32, to: f32, cx: &mut VisualTestContext| {
            let at = |x| point(px(x), px(15.));
            cx.simulate_mouse_down(at(from), MouseButton::Left, Modifiers::none());
            for x in [(from + to) / 2., to] {
                cx.simulate_mouse_move(at(x), MouseButton::Left, Modifiers::none());
            }
            cx.simulate_mouse_up(at(to), MouseButton::Left, Modifiers::none());
            let value = state.read_with(cx, |s, _| s.value());
            (value.start().round(), value.end().round())
        };
        let (start, end) = drag(20., 40., cx);
        assert!((start - 40.).abs() <= 1. && end == 80., "{start}..{end}");
        let (start, end) = drag(80., 60., cx);
        assert!(
            (start - 40.).abs() <= 1. && (end - 60.).abs() <= 1.,
            "{start}..{end}"
        );
    }
}
