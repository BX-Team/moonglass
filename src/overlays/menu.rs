use std::rc::Rc;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    Anchor, App, Div, ElementId, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, RenderOnce, Role, SharedString, Stateful,
    StatefulInteractiveElement as _, Styled as _, Window, accesskit, div, px,
};
use gpui_base::Popover;

use super::list::{Nav, cursor, list_focus};
use super::popover::card;
use crate::theme::{ActiveTheme as _, text};
use crate::{Button, IconName, icon, motion};

pub(crate) type OnAction = Rc<dyn Fn(&mut Window, &mut App)>;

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
