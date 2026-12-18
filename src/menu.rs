use std::rc::Rc;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    Anchor, App, Div, ElementId, Entity, FocusHandle, Focusable as _, InteractiveElement as _,
    IntoElement, KeyDownEvent, ParentElement as _, Pixels, RenderOnce, Role, ScrollHandle,
    SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, Window, accesskit, div,
    px,
};
use gpui_base::Popover;
use gpui_base::input::{Enter, InputState, MoveDown, MoveUp};

use super::popover::card;
use super::{Button, IconName, TextField, h_flex, icon, motion, v_flex};
use crate::theme::{ActiveTheme as _, radius, text};

/// The row of an open menu that the pointer or the keyboard is on.
struct Cursor {
    active: Option<usize>,
    /// The search text the active row was picked for.
    needle: String,
    scroll: ScrollHandle,
}

type Pick = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// What an open menu needs to follow the pointer and the keyboard.
#[derive(Clone)]
struct Nav {
    cursor: Entity<Cursor>,
    /// Which rows can be picked.
    enabled: Rc<[bool]>,
    pick: Pick,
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

    fn listen<E: gpui::InteractiveElement>(&self, panel: E) -> E {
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
            // A search field inside takes these keys as its own actions, so they are caught before it.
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
    fn row(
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

fn cursor(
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

#[derive(Clone)]
pub struct MenuItem {
    pub value: SharedString,
    pub label: SharedString,
}

impl MenuItem {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }
}

type OnSelect = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

/// A button showing the chosen item that opens the list of the others.
#[derive(IntoElement)]
pub struct Dropdown {
    id: ElementId,
    items: Vec<MenuItem>,
    selected: Option<SharedString>,
    placeholder: SharedString,
    width: Pixels,
    search: Option<Entity<InputState>>,
    disabled: bool,
    on_select: OnSelect,
}

impl Dropdown {
    pub fn new(
        id: impl Into<ElementId>,
        items: Vec<MenuItem>,
        selected: Option<SharedString>,
        on_select: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            items,
            selected,
            placeholder: SharedString::default(),
            width: px(200.),
            search: None,
            disabled: false,
            on_select: Rc::new(on_select),
        }
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }

    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }

    /// Shows the trigger greyed out and keeps the list shut.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Filters a long list by what is typed into `state`.
    pub fn searchable(mut self, state: &Entity<InputState>) -> Self {
        self.search = Some(state.clone());
        self
    }
}

impl RenderOnce for Dropdown {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = cx.theme().colors;
        let current = self
            .selected
            .as_ref()
            .and_then(|v| self.items.iter().find(|i| &i.value == v))
            .map(|i| i.label.clone());
        let has_value = current.is_some();
        let width = self.width;
        let trigger = Button::new((self.id.clone(), "trigger"))
            .outline()
            .disabled(self.disabled)
            .w(width)
            .justify_between()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .when(!has_value, |d| d.text_color(c.muted))
                    .child(current.unwrap_or(self.placeholder)),
            )
            .child(icon(IconName::ChevronDown, c.muted).size(px(12.)));
        if self.disabled {
            return trigger.into_any_element();
        }
        let items = self.items;
        let selected = self.selected;
        let search = self.search;
        let on_select = self.on_select;
        let id = self.id.clone();
        let focus = match &search {
            Some(search) => search.read(cx).focus_handle(cx),
            None => list_focus(&self.id, window, cx),
        };
        Popover::new(self.id)
            .anchor(Anchor::TopLeft)
            .offset(px(4.))
            .track_focus(&focus)
            .trigger(trigger)
            .content(move |_, window, cx| {
                let popover = cx.entity();
                let needle = search
                    .as_ref()
                    .map(|s| s.read(cx).value().to_lowercase())
                    .unwrap_or_default();
                let items: Vec<MenuItem> = items
                    .into_iter()
                    .filter(|i| needle.is_empty() || i.label.to_lowercase().contains(&needle))
                    .collect();
                let on = items
                    .iter()
                    .position(|i| selected.as_ref() == Some(&i.value));
                let cursor = cursor(&id, on, window, cx);
                cursor.update(cx, |c, _| {
                    if c.needle != needle {
                        c.needle = needle;
                        c.active = Some(0);
                    }
                });
                let labels: Vec<_> = items.iter().map(|i| i.label.clone()).collect();
                let nav = Nav {
                    cursor: cursor.clone(),
                    enabled: vec![true; items.len()].into(),
                    pick: Rc::new(move |n, window, cx| {
                        on_select(items[n].value.clone(), window, cx);
                        popover.update(cx, |p, cx| p.dismiss(window, cx));
                    }),
                };
                let (active, scroll) = {
                    let cursor = cursor.read(cx);
                    (cursor.active, cursor.scroll.clone())
                };
                let total = labels.len();
                let rows: Vec<_> = labels
                    .into_iter()
                    .enumerate()
                    .map(|(n, label)| {
                        let on = on == Some(n);
                        let rest = if on { c.sel } else { c.row.opacity(0.) };
                        nav.row(&id, n, rest, window, cx)
                            .role(Role::ListBoxOption)
                            .aria_label(label.clone())
                            .aria_selected(on)
                            .aria_position_in_set(n)
                            .aria_size_of_set(total)
                            .gap(px(8.))
                            .text_color(if on || active == Some(n) {
                                c.text
                            } else {
                                c.text2
                            })
                            .child(div().flex_1().truncate().child(label))
                            .when(on, |r| r.child(icon(IconName::Check, c.ok).size(px(13.))))
                    })
                    .collect();
                let list = nav
                    .listen(card(cx))
                    .when(search.is_none(), |list| list.track_focus(&focus))
                    .w(width)
                    .p(px(4.))
                    .gap(px(2.))
                    .when_some(search, |col, s| {
                        col.child(
                            TextField::new(&s)
                                .leading(IconName::Search)
                                .clearable()
                                .mb(px(2.)),
                        )
                    })
                    .child(
                        v_flex()
                            .id((id.clone(), "list"))
                            .role(Role::ListBox)
                            .max_h(px(300.))
                            .overflow_y_scroll()
                            .track_scroll(&scroll)
                            .gap(px(2.))
                            .children(rows),
                    );
                motion::enter((id, "menu-in"), list, -6., window, cx)
            })
            .into_any_element()
    }
}

fn list_focus(id: &ElementId, window: &mut Window, cx: &mut App) -> FocusHandle {
    window
        .use_keyed_state((id.clone(), "list-focus"), cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone()
}

pub(crate) type OnAction = Rc<dyn Fn(&mut Window, &mut App)>;

/// One line of an [`ActionMenu`].
#[derive(Clone)]
pub enum MenuEntry {
    Caption(SharedString),
    Separator,
    Action {
        icon: Option<IconName>,
        label: SharedString,
        checked: bool,
        danger: bool,
        disabled: bool,
        run: OnAction,
    },
}

impl MenuEntry {
    pub fn action(
        label: impl Into<SharedString>,
        run: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self::Action {
            icon: None,
            label: label.into(),
            checked: false,
            danger: false,
            disabled: false,
            run: Rc::new(run),
        }
    }

    pub fn icon(mut self, name: IconName) -> Self {
        if let Self::Action { icon, .. } = &mut self {
            *icon = Some(name);
        }
        self
    }

    pub fn checked(mut self, on: bool) -> Self {
        if let Self::Action { checked, .. } = &mut self {
            *checked = on;
        }
        self
    }

    pub fn danger(mut self) -> Self {
        if let Self::Action { danger, .. } = &mut self {
            *danger = true;
        }
        self
    }

    pub fn disabled(mut self, off: bool) -> Self {
        if let Self::Action { disabled, .. } = &mut self {
            *disabled = off;
        }
        self
    }
}

/// A trigger button opening a list of actions, with optional captions between groups.
#[derive(IntoElement)]
pub struct ActionMenu {
    id: ElementId,
    trigger: Button,
    entries: Vec<MenuEntry>,
    width: Pixels,
    anchor: Anchor,
}

impl ActionMenu {
    pub fn new(id: impl Into<ElementId>, trigger: Button, entries: Vec<MenuEntry>) -> Self {
        Self {
            id: id.into(),
            trigger,
            entries,
            width: px(220.),
            anchor: Anchor::TopRight,
        }
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }

    /// Opens under the trigger's left edge instead of its right one.
    pub fn left(mut self) -> Self {
        self.anchor = Anchor::TopLeft;
        self
    }
}

impl RenderOnce for ActionMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let entries: Rc<[MenuEntry]> = self.entries.into();
        let width = self.width;
        let focus = list_focus(&self.id, window, cx);
        let id = self.id.clone();
        Popover::new(self.id)
            .anchor(self.anchor)
            .offset(px(4.))
            .track_focus(&focus)
            .trigger(self.trigger)
            .content(move |_, window, cx| {
                let popover = cx.entity();
                let dismiss: OnAction =
                    Rc::new(move |window, cx| popover.update(cx, |p, cx| p.dismiss(window, cx)));
                let list = menu_panel(id.clone(), entries, width, &focus, dismiss, window, cx);
                motion::enter((id, "menu-in"), list, -6., window, cx)
            })
    }
}

/// The card of a menu: its entries, each closing the menu through `dismiss` before running.
pub(crate) fn menu_panel(
    id: ElementId,
    entries: Rc<[MenuEntry]>,
    width: Pixels,
    focus: &FocusHandle,
    dismiss: OnAction,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let c = cx.theme().colors;
    let nav = Nav {
        cursor: cursor(&id, None, window, cx),
        enabled: entries
            .iter()
            .map(|e| {
                matches!(
                    e,
                    MenuEntry::Action {
                        disabled: false,
                        ..
                    }
                )
            })
            .collect(),
        pick: {
            let entries = entries.clone();
            Rc::new(move |n, window, cx| {
                if let MenuEntry::Action { run, .. } = &entries[n] {
                    dismiss(window, cx);
                    run(window, cx);
                }
            })
        },
    };
    let rows: Vec<_> = entries
        .iter()
        .enumerate()
        .map(|(n, entry)| match entry {
            MenuEntry::Separator => div()
                .my(px(4.))
                .mx(px(4.))
                .h(px(1.))
                .bg(c.border)
                .into_any_element(),
            MenuEntry::Caption(caption) => div()
                .px(px(8.))
                .pt(px(6.))
                .pb(px(2.))
                .text_size(text::CAPTION)
                .text_color(c.muted)
                .child(caption.clone())
                .into_any_element(),
            MenuEntry::Action {
                icon: glyph,
                label,
                checked,
                danger,
                ..
            } => {
                let ink = if *danger {
                    c.danger
                } else if *checked {
                    c.text
                } else {
                    c.text2
                };
                nav.row(&id, n, c.row.opacity(0.), window, cx)
                    .role(if *checked {
                        Role::MenuItemCheckBox
                    } else {
                        Role::MenuItem
                    })
                    .aria_label(label.clone())
                    .gap(px(10.))
                    .text_color(ink)
                    .when_some(*glyph, |r, g| r.child(icon(g, ink)))
                    .child(div().flex_1().truncate().child(label.clone()))
                    .when(*checked, |r| {
                        r.aria_toggled(accesskit::Toggled::True)
                            .child(icon(IconName::Check, c.ok).size(px(13.)))
                    })
                    .into_any_element()
            }
        })
        .collect();
    nav.listen(card(cx))
        .id((id, "menu"))
        .role(Role::Menu)
        .track_focus(focus)
        .w(width)
        .p(px(4.))
        .gap(px(1.))
        .children(rows)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use gpui::{AppContext as _, Context, Render, TestAppContext, VisualTestContext};

    use super::*;

    type Log = Rc<RefCell<Vec<SharedString>>>;

    struct Page {
        log: Log,
        search: Option<Entity<InputState>>,
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let log = self.log.clone();
            let items = ["one", "two", "three"].map(|v| MenuItem::new(v, v));
            let dropdown = Dropdown::new("pick", items.into(), None, move |v, _, _| {
                log.borrow_mut().push(v)
            });
            let dropdown = match &self.search {
                Some(search) => dropdown.searchable(search),
                None => dropdown,
            };
            div().size_full().child(dropdown)
        }
    }

    fn open_page(search: bool, cx: &mut TestAppContext) -> (Log, &mut VisualTestContext) {
        cx.update(crate::init);
        let log = Log::default();
        let (_, cx) = cx.add_window_view(|window, cx| {
            let search = search.then(|| cx.new(|cx| InputState::new(window, cx)));
            let log = log.clone();
            let page = cx.new(|cx| {
                if let Some(search) = &search {
                    cx.observe(search, |_, _, cx| cx.notify()).detach();
                }
                Page { log, search }
            });
            gpui_base::Root::new(page, window, cx)
        });
        cx.run_until_parked();
        (log, cx)
    }

    fn click_trigger(cx: &mut VisualTestContext) {
        cx.simulate_click(gpui::point(px(20.), px(10.)), gpui::Modifiers::none());
        cx.run_until_parked();
    }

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

    #[gpui::test]
    fn a_dropdown_is_picked_from_the_keyboard(cx: &mut TestAppContext) {
        let (log, cx) = open_page(false, cx);
        click_trigger(cx);
        cx.simulate_keystrokes("down down enter");
        assert_eq!(*log.borrow(), ["two"]);
    }

    #[gpui::test]
    fn the_search_field_leaves_arrows_and_enter_to_the_list(cx: &mut TestAppContext) {
        let (log, cx) = open_page(true, cx);
        click_trigger(cx);
        cx.simulate_input("t");
        cx.run_until_parked();
        cx.simulate_keystrokes("down enter");
        assert_eq!(*log.borrow(), ["three"]);
    }

    #[gpui::test]
    fn a_context_menu_returns_focus_before_its_action_runs(cx: &mut TestAppContext) {
        let (log, cx) = open_page(false, cx);
        let before = cx.update(|window, cx| {
            let focus = cx.focus_handle();
            focus.focus(window, cx);
            focus
        });
        let open = |cx: &mut VisualTestContext| {
            let (log, before) = (log.clone(), before.clone());
            let run = move |window: &mut Window, _: &mut App| {
                assert!(before.is_focused(window));
                log.borrow_mut().push("run".into());
            };
            let entries = vec![
                MenuEntry::Caption("Caption".into()),
                MenuEntry::action("Run", run),
            ];
            cx.update(|window, cx| {
                crate::context_menu::open(gpui::point(px(50.), px(50.)), entries, window, cx)
            });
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
