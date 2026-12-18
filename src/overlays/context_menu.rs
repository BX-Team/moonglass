use std::rc::Rc;

use gpui::{
    AnyElement, App, FocusHandle, InteractiveElement as _, IntoElement, ParentElement as _, Pixels,
    Point, Styled as _, Window, anchored, deferred, div, point, px,
};
use gpui_base::FocusTrapElement as _;

use super::host;
use super::menu::{MenuEntry, OnAction, menu_panel};
use crate::motion;

const WIDTH: f32 = 220.;

/// Opens a menu at the pointer, replacing one already open; any press outside or Escape closes it.
pub fn open(position: Point<Pixels>, entries: Vec<MenuEntry>, window: &mut Window, cx: &mut App) {
    close(window, cx);
    let focus = cx.focus_handle();
    let previous = window.focused(cx);
    focus.focus(window, cx);
    host::of(window, cx).update(cx, |o, cx| {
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

pub fn close(window: &mut Window, cx: &mut App) {
    let menu = host::of(window, cx).update(cx, |o, cx| {
        cx.notify();
        o.menu.take()
    });
    if let Some(menu) = menu {
        host::restore_focus(&menu.focus, menu.previous, window, cx);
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

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use gpui::{AppContext as _, Context, Render, TestAppContext, VisualTestContext};

    use super::*;

    struct Page;

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
        }
    }

    #[gpui::test]
    fn a_context_menu_returns_focus_before_its_action_runs(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let log = Rc::new(RefCell::new(Vec::new()));
        let (_, cx) = cx.add_window_view(|window, cx| {
            let page = cx.new(|_| Page);
            gpui_base::Root::new(page, window, cx)
        });
        let before = cx.update(|window, cx| {
            let focus = cx.focus_handle();
            focus.focus(window, cx);
            focus
        });
        let open = |cx: &mut VisualTestContext| {
            let (log, before) = (log.clone(), before.clone());
            let run = move |window: &mut Window, _: &mut App| {
                assert!(before.is_focused(window));
                log.borrow_mut().push("run");
            };
            let entries = vec![
                MenuEntry::Caption("Caption".into()),
                MenuEntry::action("Run", run),
            ];
            cx.update(|window, cx| super::open(gpui::point(px(50.), px(50.)), entries, window, cx));
            cx.run_until_parked();
        };
        open(cx);
        cx.simulate_keystrokes("escape");
        assert!(cx.update(|window, _| before.is_focused(window)));
        assert!(log.borrow().is_empty());
        open(cx);
        cx.simulate_keystrokes("down enter");
        assert_eq!(*log.borrow(), ["run"]);
    }
}
