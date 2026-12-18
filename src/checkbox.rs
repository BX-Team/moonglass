use std::rc::Rc;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, Styled as _, Window, div, px,
};
use gpui_base::CheckboxState;

use super::{IconName, h_flex, icon, motion};
use crate::theme::{ActiveTheme as _, radius};

type Handler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// A 16 px check box, optionally followed by a clickable label.
#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    checked: bool,
    disabled: bool,
    label: Option<AnyElement>,
    accessible: Option<SharedString>,
    on_change: Option<Handler>,
}

impl Checkbox {
    pub fn new(id: impl Into<ElementId>, checked: bool) -> Self {
        Self {
            id: id.into(),
            checked,
            disabled: false,
            label: None,
            accessible: None,
            on_change: None,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Text beside the box; it toggles it too.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        self.accessible.get_or_insert(label.clone());
        self.label = Some(label.into_any_element());
        self
    }

    /// Anything beside the box, such as a name over a hint; it toggles it too.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.label = Some(content.into_any_element());
        self
    }

    pub fn accessible(mut self, name: impl Into<SharedString>) -> Self {
        self.accessible = Some(name.into());
        self
    }

    /// Runs with the new state; takes a `cx.listener` as it is.
    pub fn on_change(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = cx.theme().colors;
        let on = self.checked;
        let key = format!("checkbox:{}", self.id);
        let fill = motion::animate(
            SharedString::from(format!("{key}:fill")),
            if on { c.accent } else { c.accent.opacity(0.) },
            window,
            cx,
        );
        let edge = motion::animate(
            SharedString::from(format!("{key}:edge")),
            if on { c.accent } else { c.muted },
            window,
            cx,
        );
        let mark = div()
            .size(px(16.))
            .flex_none()
            .rounded(radius::XS)
            .border_1()
            .border_color(edge)
            .bg(fill)
            .flex()
            .items_center()
            .justify_center()
            .when(on, |d| {
                d.child(icon(IconName::Check, c.on_accent).size(px(11.)))
            });
        let on_change = self.on_change.filter(|_| !self.disabled);
        gpui_base::Checkbox::new(self.id)
            .checked(on)
            .disabled(self.disabled)
            .when_some(self.accessible, |b, name| b.accessibility_label(name))
            .when_some(on_change, |b, f| {
                b.on_change(move |state, _, w, cx| f(&(state == CheckboxState::Checked), w, cx))
            })
            .map(|b| {
                if self.disabled {
                    b.opacity(0.5)
                } else {
                    b.cursor_pointer()
                }
            })
            .rounded(radius::XS)
            .focus_visible(|s| s.border_1().border_color(c.accent))
            .child(
                h_flex()
                    .gap(px(8.))
                    .items_start()
                    .child(div().pt(px(2.)).child(mark))
                    .when_some(self.label, |row, label| {
                        row.child(div().flex_1().min_w_0().child(label))
                    }),
            )
    }
}
