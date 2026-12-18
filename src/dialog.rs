use std::rc::Rc;

use gpui::{
    AnyElement, App, FocusHandle, IntoElement, ParentElement as _, Pixels, SharedString,
    Styled as _, Window, div, hsla, px,
};
use gpui_base::DialogPopup;

use super::{UiText as _, motion, overlay};
use crate::theme::{ActiveTheme as _, Elevation, radius};

type Content = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;
type OnClose = Rc<dyn Fn(&mut Window, &mut App)>;

/// A card over the dimmed window; one is open at a time, and opening another replaces it.
#[derive(Clone)]
pub struct Dialog {
    label: SharedString,
    content: Content,
    width: Pixels,
    dismissable: bool,
    on_close: Option<OnClose>,
}

impl Dialog {
    /// `label` names the dialog for screen readers; `content` draws it, such as by cloning a view.
    pub fn new<E: IntoElement>(
        label: impl Into<SharedString>,
        content: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            content: Rc::new(move |window, cx| content(window, cx).into_any_element()),
            width: px(420.),
            dismissable: true,
            on_close: None,
        }
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }

    /// Whether Escape and a press on the backdrop close it; they do by default.
    pub fn dismissable(mut self, dismissable: bool) -> Self {
        self.dismissable = dismissable;
        self
    }

    /// Runs once the dialog starts to close, whatever closed it.
    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }

    /// Opens the dialog and focuses it; focus one of its fields after this, not before.
    pub fn open(self, window: &mut Window, cx: &mut App) {
        let overlays = overlay::of(window, cx);
        let replaced = overlays.update(cx, |o, _| o.dialog.take());
        let focus = cx.focus_handle();
        let previous = match replaced {
            Some(old) => {
                if !old.closing {
                    old.announce_close(window, cx);
                }
                old.previous
            }
            None => window.focused(cx),
        };
        focus.focus(window, cx);
        overlays.update(cx, |o, cx| {
            let serial = o.next_serial();
            o.dialog = Some(OpenDialog {
                dialog: self,
                focus,
                previous,
                serial,
                closing: false,
            });
            cx.notify();
        });
    }
}

/// Whether the window shows a dialog that is not already closing.
pub fn is_open(window: &Window, cx: &App) -> bool {
    let overlays = overlay::of(window, cx);
    overlays
        .read(cx)
        .dialog
        .as_ref()
        .is_some_and(|d| !d.closing)
}

/// Closes the window's dialog, if it has one.
pub fn close(window: &mut Window, cx: &mut App) {
    let overlays = overlay::of(window, cx);
    let closing = overlays.update(cx, |o, cx| {
        let open = o.dialog.as_mut().filter(|d| !d.closing)?;
        open.closing = true;
        cx.notify();
        Some(open.clone())
    });
    let Some(closing) = closing else {
        return;
    };
    overlay::restore_focus(&closing.focus, closing.previous.clone(), window, cx);
    closing.announce_close(window, cx);
    let serial = closing.serial;
    overlays.update(cx, |o, cx| {
        if cx.reduce_motion() {
            o.dialog = None;
            return;
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(motion::EXIT).await;
            let _ = this.update(cx, |o, cx| {
                if o.dialog.as_ref().is_some_and(|d| d.serial == serial) {
                    o.dialog = None;
                    cx.notify();
                }
            });
        })
        .detach();
    });
}

#[derive(Clone)]
pub(crate) struct OpenDialog {
    dialog: Dialog,
    focus: FocusHandle,
    previous: Option<FocusHandle>,
    serial: u64,
    /// Set while the dialog fades out.
    closing: bool,
}

impl OpenDialog {
    fn announce_close(&self, window: &mut Window, cx: &mut App) {
        // Deferred, as the caller may be updating the very entity the callback updates.
        if let Some(f) = self.dialog.on_close.clone() {
            window.defer(cx, move |window, cx| f(window, cx));
        }
    }

    pub fn render(&self, window: &mut Window, cx: &mut App) -> AnyElement {
        let dismissable = self.dialog.dismissable;
        let content = (self.dialog.content)(window, cx);
        let t = motion::leave(("dialog", self.serial), self.closing, window, cx);
        let theme = cx.theme();
        let (c, shadow) = (theme.colors, theme.shadow(Elevation::Dialog));
        let width = self
            .dialog
            .width
            .min(window.viewport_size().width - px(32.));
        let popup = DialogPopup::new()
            .ui_text(cx)
            .w(width)
            .rounded(radius::XL)
            .border_1()
            .border_color(c.border)
            .bg(c.panel)
            .shadow(shadow)
            .relative()
            .opacity(t)
            .top(px((1. - t) * 12.))
            .child(content);
        gpui_base::Dialog::new(cx)
            .accessibility_label(self.dialog.label.clone())
            .focus_handle(self.focus.clone())
            .close_on_escape(dismissable)
            .close_on_backdrop_press(dismissable)
            .backdrop(div().size_full().bg(hsla(0., 0., 0., 0.45)).opacity(t))
            .on_ok(|_, _, cx| {
                // Enter belongs to the focused button, not to the dialog around it.
                cx.propagate();
                false
            })
            .on_close(|_, window, cx| close(window, cx))
            .child(popup)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use gpui::{AppContext as _, Context, Render, TestAppContext};

    use super::*;

    struct Page;

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
        }
    }

    #[gpui::test]
    fn a_dialog_opened_while_another_fades_out_stays(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|window, cx| {
            let page = cx.new(|_| Page);
            gpui_base::Root::new(page, window, cx)
        });
        let closed = Rc::new(Cell::new(0));
        let dialog = {
            let closed = closed.clone();
            Dialog::new("Test", |_, _| div()).on_close(move |_, _| closed.set(closed.get() + 1))
        };
        cx.update(|window, cx| dialog.clone().open(window, cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert_eq!(closed.get(), 1);
        cx.update(|window, cx| {
            assert!(!is_open(window, cx));
            dialog.open(window, cx);
        });
        cx.executor().advance_clock(motion::EXIT * 2);
        cx.run_until_parked();
        assert!(cx.update(|window, cx| is_open(window, cx)));
        assert_eq!(closed.get(), 1);
    }
}
