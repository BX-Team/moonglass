mod controls;
mod labels;
mod layout;
mod overlays;
mod style;

pub use gpui;
pub use gpui_base as base;
#[cfg(not(any(target_os = "ios", target_os = "android")))]
pub use gpui_platform as platform;
#[cfg(target_family = "wasm")]
pub use gpui_web as web;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub use controls::button::{Button, ButtonSize};
pub use controls::checkbox::Checkbox;
pub use controls::copy::copy_button;
pub use controls::dropdown::{Dropdown, MenuItem};
pub use controls::field::{TextArea, TextField, textarea};
pub use controls::slider::Slider;
pub use controls::switch::Switch;
pub use controls::tabs::Tabs;
pub use controls::{code, copy};
pub use labels::{Labels, set_labels};
pub use layout::chip::{Tone, chip, meter};
pub use layout::chrome::{self, TitleBar};
pub use layout::nav::{nav_row, placeholder};
pub use layout::scroll::{ContainScroll, scrollbar, scrollbar_overlay, scrollbars};
pub use layout::section::{Section, caption, setting_block, setting_row};
pub use layout::tile::tile;
pub use overlays::dialog::Dialog;
pub use overlays::menu::{ActionMenu, MenuEntry};
pub use overlays::popover::Popover;
pub use overlays::tooltip::tooltip;
pub use overlays::{context_menu, dialog, toast};
pub use style::assets::Assets;
pub use style::icon::{IconName, icon};
pub use style::theme::{ActiveTheme, Palette, ThemeMode};
pub use style::typography::{UiText, W_HEAVY, W_SEMIBOLD};
pub use style::{motion, theme};

pub use gpui_base::{h_flex, v_flex};

pub(crate) use labels::labels;

use std::{cell::RefCell, rc::Rc};

use gpui::{AnyWindowHandle, App, AppContext as _, Entity, Render, Task, Window, WindowOptions};

/// The desktop or web application; its platform comes with moonglass.
#[cfg(not(any(target_os = "ios", target_os = "android")))]
pub fn application() -> gpui::Application {
    gpui_platform::application()
}

/// Sets up GPUI Base, the theme and the default labels; call once before opening a window.
pub fn init(cx: &mut App) {
    gpui_base::init(cx);
    theme::init(cx);
    overlays::host::init(cx);
    cx.set_global(Labels::default());
}

/// Opens a window with GPUI Base's root around the view `build` returns.
/// Dropping the task before it finishes cancels the window.
pub fn open_window<V: Render>(
    options: WindowOptions,
    cx: &mut App,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
) -> Task<gpui::Result<(AnyWindowHandle, Entity<V>)>> {
    let built = Rc::new(RefCell::new(None));
    let window = cx.open_window(options, {
        let built = built.clone();
        move |window, cx| {
            let view = build(window, cx);
            *built.borrow_mut() = Some(view.clone());
            cx.new(|cx| gpui_base::Root::new(view, window, cx))
        }
    });
    cx.spawn(async move |_| {
        let window = window.await?;
        let view = built
            .borrow_mut()
            .take()
            .expect("open_window ran its build closure");
        Ok((window.into(), view))
    })
}
