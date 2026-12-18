use std::rc::Rc;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    Anchor, App, ElementId, Entity, Focusable as _, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, div, px,
};
use gpui_base::Popover;
use gpui_base::input::InputState;

use crate::overlays::list::{Nav, cursor, list_focus};
use crate::overlays::popover::card;
use crate::theme::ActiveTheme as _;
use crate::{Button, IconName, TextField, icon, motion, v_flex};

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
}
