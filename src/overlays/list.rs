use std::rc::Rc;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    App, Div, ElementId, Entity, FocusHandle, InteractiveElement as _, KeyDownEvent, ScrollHandle,
    SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, Window, px,
};
use gpui_base::input::{Enter, MoveDown, MoveUp};

use crate::theme::{ActiveTheme as _, radius};
use crate::{h_flex, motion};

/// The row of an open menu that the pointer or the keyboard is on.
pub(crate) struct Cursor {
    pub active: Option<usize>,
    /// The search text the active row was picked for.
    pub needle: String,
    pub scroll: ScrollHandle,
}

pub(crate) type Pick = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(Clone)]
pub(crate) struct Nav {
    pub cursor: Entity<Cursor>,
    pub enabled: Rc<[bool]>,
    pub pick: Pick,
}

impl Nav {
    fn go(&self, key: &str, window: &mut Window, cx: &mut App) -> bool {
        let at = self.cursor.read(cx).active;
        if matches!(key, "enter" | "space") {
            if let Some(n) = at.filter(|n| self.enabled.get(*n) == Some(&true)) {
                (self.pick)(n, window, cx);
            }
            return true;
        }
        let Some(next) = step(key, at, &self.enabled) else {
            return false;
        };
        self.cursor.update(cx, |c, _| {
            c.active = Some(next);
            c.scroll.scroll_to_item(next);
        });
        window.refresh();
        true
    }

    pub fn listen<E: gpui::InteractiveElement>(&self, panel: E) -> E {
        let [keys, up, down, enter] = [(); 4].map(|()| self.clone());
        panel
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let stroke = &event.keystroke;
                // A held Enter that opened the menu must not pick from it too.
                if !stroke.modifiers.modified()
                    && !(event.is_held && matches!(stroke.key.as_str(), "enter" | "space"))
                    && keys.go(&stroke.key, window, cx)
                {
                    cx.stop_propagation();
                }
            })
            // Captured, as a search field inside would take these keys as its own actions.
            .capture_action(move |_: &MoveUp, window, cx| {
                up.go("up", window, cx);
                cx.stop_propagation();
            })
            .capture_action(move |_: &MoveDown, window, cx| {
                down.go("down", window, cx);
                cx.stop_propagation();
            })
            .capture_action(move |_: &Enter, window, cx| {
                enter.go("enter", window, cx);
                cx.stop_propagation();
            })
    }

    /// Row `n`, lit while the cursor is on it and picked by a click.
    pub fn row(
        &self,
        key: &ElementId,
        n: usize,
        rest: gpui::Hsla,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let c = cx.theme().colors;
        let enabled = self.enabled[n];
        let active = self.cursor.read(cx).active == Some(n);
        let lit = active && enabled && rest.a == 0.;
        let bg = motion::animate(
            ElementId::from((key.clone(), SharedString::from(format!("bg-{n}")))),
            if lit { c.row } else { rest },
            window,
            cx,
        );
        let (cursor, view, pick) = (
            self.cursor.clone(),
            window.current_view(),
            self.pick.clone(),
        );
        h_flex()
            .id(n)
            .flex_none()
            .h(px(28.))
            .px(px(8.))
            .rounded(radius::SM)
            .bg(bg)
            .when(active, |r| r.aria_active_descendant())
            .on_hover(move |on, _, cx| {
                cursor.update(cx, |c, _| {
                    if *on {
                        c.active = Some(n);
                    } else if c.active == Some(n) {
                        c.active = None;
                    }
                });
                cx.notify(view);
            })
            .when(enabled, |r| {
                r.cursor_pointer()
                    .on_click(move |_, window, cx| pick(n, window, cx))
            })
            .when(!enabled, |r| r.opacity(0.5))
    }
}

/// Where `key` moves the cursor: to the next row that can be picked, around the ends.
fn step(key: &str, at: Option<usize>, enabled: &[bool]) -> Option<usize> {
    let len = enabled.len();
    let forward = |from: usize| (0..len).map(|i| (from + i) % len).find(|n| enabled[*n]);
    let back = |from: usize| {
        (0..len)
            .map(|i| (from + len - i) % len)
            .find(|n| enabled[*n])
    };
    if len == 0 {
        return None;
    }
    match key {
        "down" => forward(at.map_or(0, |n| n + 1)),
        "up" => back(at.map_or(len - 1, |n| n + len - 1)),
        "home" => forward(0),
        "end" => back(len - 1),
        _ => None,
    }
}

pub(crate) fn cursor(
    key: &ElementId,
    active: Option<usize>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<Cursor> {
    window.use_keyed_state((key.clone(), "cursor"), cx, |_, _| {
        let scroll = ScrollHandle::new();
        if let Some(n) = active {
            scroll.scroll_to_item(n);
        }
        Cursor {
            active,
            needle: String::new(),
            scroll,
        }
    })
}

pub(crate) fn list_focus(id: &ElementId, window: &mut Window, cx: &mut App) -> FocusHandle {
    window
        .use_keyed_state((id.clone(), "list-focus"), cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_skip_rows_that_cannot_be_picked() {
        let rows = [false, true, false, true];
        assert_eq!(step("down", None, &rows), Some(1));
        assert_eq!(step("down", Some(3), &rows), Some(1));
        assert_eq!(step("up", None, &rows), Some(3));
        assert_eq!(step("up", Some(1), &rows), Some(3));
        assert_eq!(step("down", Some(0), &[false]), None);
        assert_eq!(step("up", None, &[]), None);
    }
}
