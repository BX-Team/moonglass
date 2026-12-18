use std::rc::Rc;

use gpui::{
    AnyElement, App, FocusHandle, InteractiveElement as _, IntoElement, ParentElement as _, Pixels,
    Point, Styled as _, Window, anchored, deferred, div, point, px,
};
use gpui_base::FocusTrapElement as _;

use super::menu::{MenuEntry, OnAction, menu_panel};
use super::{motion, overlay};

const WIDTH: f32 = 220.;

/// Opens a menu at the pointer, replacing one already open; any press outside or Escape closes it.
pub fn open(position: Point<Pixels>, entries: Vec<MenuEntry>, window: &mut Window, cx: &mut App) {
    close(window, cx);
    let focus = cx.focus_handle();
    let previous = window.focused(cx);
    focus.focus(window, cx);
    overlay::of(window, cx).update(cx, |o, cx| {
        let serial = o.next_serial();
        o.menu = Some(OpenMenu {
            position,
            entries: entries.into(),
            focus,
            previous,
            serial,
        });
        cx.notify();
    });
}

/// Closes the window's context menu, if it has one.
pub fn close(window: &mut Window, cx: &mut App) {
    let menu = overlay::of(window, cx).update(cx, |o, cx| {
        cx.notify();
        o.menu.take()
    });
    if let Some(menu) = menu {
        overlay::restore_focus(&menu.focus, menu.previous, window, cx);
    }
}

pub(crate) struct OpenMenu {
    position: Point<Pixels>,
    entries: Rc<[MenuEntry]>,
    focus: FocusHandle,
    previous: Option<FocusHandle>,
    serial: u64,
}

impl OpenMenu {
    pub fn render(&self, window: &mut Window, cx: &mut App) -> AnyElement {
        let viewport = window.viewport_size();
        let dismiss: OnAction = Rc::new(close);
        let list = menu_panel(
            ("context-menu", self.serial).into(),
            self.entries.clone(),
            px(WIDTH),
            &self.focus,
            dismiss,
            window,
            cx,
        );
        let list = motion::enter(("context-menu-in", self.serial), list, -4., window, cx);
        let panel = div()
            .on_any_mouse_down(|_, _, cx| cx.stop_propagation())
            .on_key_down(|event, window, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    close(window, cx);
                }
            })
            .child(list)
            .focus_trap("context-menu", &self.focus);
        deferred(
            anchored().position(point(px(0.), px(0.))).child(
                div()
                    .id("context-menu-backdrop")
                    .w(viewport.width)
                    .h(viewport.height)
                    .occlude()
                    .on_any_mouse_down(|_, window, cx| {
                        cx.stop_propagation();
                        close(window, cx);
                    })
                    .on_scroll(|_, window, cx| close(window, cx))
                    .child(anchored().position(self.position).child(panel)),
            ),
        )
        .with_priority(30)
        .into_any_element()
    }
}
