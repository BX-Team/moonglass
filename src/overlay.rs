use gpui::{
    AnyElement, App, Context, Entity, FocusHandle, IntoElement, ParentElement as _, Render,
    Styled as _, Window, div,
};
use gpui_base::{Root, RootPlugin};

use crate::context_menu::OpenMenu;
use crate::dialog::OpenDialog;

/// The window's layer for the dialog and the context menu, mounted by GPUI Base's root.
pub(crate) struct Overlays {
    pub dialog: Option<OpenDialog>,
    pub menu: Option<OpenMenu>,
    serial: u64,
}

impl Overlays {
    /// Tells one opening from the next, so entrances replay and a late close spares a newer one.
    pub fn next_serial(&mut self) -> u64 {
        self.serial += 1;
        self.serial
    }
}

pub(crate) fn init(cx: &mut App) {
    Root::register_plugin(cx, |_, _| Overlays {
        dialog: None,
        menu: None,
        serial: 0,
    });
}

pub(crate) fn of(window: &Window, cx: &App) -> Entity<Overlays> {
    Root::read(window, cx)
        .plugin()
        .expect("the window was opened after moonglass::init")
}

/// Gives focus back to what had it before an overlay took it, unless it has moved on since.
pub(crate) fn restore_focus(
    overlay: &FocusHandle,
    previous: Option<FocusHandle>,
    window: &mut Window,
    cx: &mut App,
) {
    if !overlay.contains_focused(window, cx) {
        return;
    }
    match previous {
        Some(previous) => previous.focus(window, cx),
        None => window.blur(cx),
    }
}

impl Render for Overlays {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dialog: Option<AnyElement> = self.dialog.as_ref().map(|d| d.render(window, cx));
        let menu: Option<AnyElement> = self.menu.as_ref().map(|m| m.render(window, cx));
        div().absolute().children(dialog).children(menu)
    }
}

impl RootPlugin for Overlays {
    fn has_open_layers(&self, _: &App) -> bool {
        self.dialog.is_some() || self.menu.is_some()
    }
}
