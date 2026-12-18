use gpui::{
    Axis, Div, InteractiveElement as _, ParentElement as _, ScrollHandle,
    StatefulInteractiveElement, Styled as _, div, px,
};
use gpui_base::{Scrollbar, ScrollbarHandle};

/// A list scrolling inside a scrolling page keeps the wheel while it has more to show,
/// instead of scrolling the page along with it.
pub trait ContainScroll: StatefulInteractiveElement + Sized {
    fn contain_scroll(self, handle: &ScrollHandle) -> Self {
        let room = handle.clone();
        self.track_scroll(handle).on_scroll(move |_, _, cx| {
            if room.max_offset().y > px(0.) {
                cx.stop_propagation();
            }
        })
    }
}

impl<T: StatefulInteractiveElement> ContainScroll for T {}

/// A vertical scrollbar laid over a scrolling element; place it in a `relative` parent.
#[track_caller]
pub fn scrollbar<H: ScrollbarHandle + Clone>(handle: &H) -> Div {
    scrollbar_overlay(handle, Scrollbar::vertical(handle), &[Axis::Vertical])
}

#[track_caller]
pub fn scrollbars<H: ScrollbarHandle + Clone>(handle: &H) -> Div {
    scrollbar_overlay(
        handle,
        Scrollbar::new(handle),
        &[Axis::Vertical, Axis::Horizontal],
    )
}

/// Lays `bar` over its element, keeping the pointer off the content under each track that scrolls.
pub fn scrollbar_overlay<H: ScrollbarHandle>(handle: &H, bar: Scrollbar, axes: &[Axis]) -> Div {
    let view = handle.viewport_bounds().size;
    let content = handle.content_size();
    let guard = |axis: Axis| {
        let track = div().absolute().block_mouse_except_scroll();
        match axis {
            Axis::Vertical => track.top_0().bottom_0().right_0().w(Scrollbar::width()),
            Axis::Horizontal => track.left_0().right_0().bottom_0().h(Scrollbar::width()),
        }
    };
    div()
        .absolute()
        .inset_0()
        .children(axes.iter().copied().filter_map(|axis| {
            let overflows = match axis {
                Axis::Vertical => content.height > view.height,
                Axis::Horizontal => content.width > view.width,
            };
            overflows.then(|| guard(axis))
        }))
        .child(bar.viewport_from_layout())
}
