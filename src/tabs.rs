use std::rc::Rc;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, div, px, relative,
};

use super::{h_flex, motion};
use crate::theme::ActiveTheme as _;

type OnSelect = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Pill tabs: the open one sits on a pill that slides between them, the rest are muted text.
#[derive(IntoElement)]
pub struct Tabs {
    id: ElementId,
    labels: Vec<SharedString>,
    selected: usize,
    fill: bool,
    counts: Vec<SharedString>,
    on_select: OnSelect,
}

impl Tabs {
    pub fn new(
        id: impl Into<ElementId>,
        labels: Vec<SharedString>,
        selected: usize,
        on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            labels,
            selected,
            fill: false,
            counts: Vec::new(),
            on_select: Rc::new(on_select),
        }
    }

    /// Stretches the tabs to share the full width, as a segmented control.
    pub fn fill(mut self) -> Self {
        self.fill = true;
        self
    }

    /// A small muted number after each label, in label order; an empty one shows nothing.
    pub fn counts(mut self, counts: Vec<SharedString>) -> Self {
        self.counts = counts;
        self
    }
}

impl RenderOnce for Tabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = cx.theme().colors;
        let key = format!("tabs:{}", self.id);
        let mono = cx.theme().mono.clone();
        let mut counts = self.counts.into_iter();
        let tabs: Vec<AnyElement> = self
            .labels
            .into_iter()
            .enumerate()
            .map(|(i, label)| {
                let on = i == self.selected;
                let f = self.on_select.clone();
                let count = counts.next().filter(|n| !n.is_empty());
                let hover =
                    motion::hover(SharedString::from(format!("{key}:{i}:hover")), window, cx);
                let fg = motion::animate(
                    SharedString::from(format!("{key}:{i}:fg")),
                    match (on, hover.on) {
                        (true, _) => c.text,
                        (false, true) => c.text2,
                        _ => c.muted,
                    },
                    window,
                    cx,
                );
                hover
                    .track(gpui_base::Button::new(SharedString::from(format!(
                        "tab-{i}"
                    ))))
                    .role(Role::Tab)
                    .selected(on)
                    .h(px(28.))
                    .line_height(relative(1.4))
                    .px(px(12.))
                    .when(self.fill, |b| b.flex_1().justify_center())
                    .rounded(px(6.))
                    .cursor_pointer()
                    .gap(px(6.))
                    .text_color(fg)
                    .on_click(move |_, window, cx| f(i, window, cx))
                    // The bold copy keeps its width, so picking a tab never moves the others.
                    .child(
                        div()
                            .relative()
                            .child(
                                div()
                                    .invisible()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(label.clone()),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .inset_0()
                                    .flex()
                                    .justify_center()
                                    .when(on, |d| d.font_weight(FontWeight::SEMIBOLD))
                                    .child(label),
                            ),
                    )
                    .when_some(count, |b, n| {
                        b.child(
                            div()
                                .font_family(mono.clone())
                                .text_size(px(11.))
                                .text_color(c.muted)
                                .child(n),
                        )
                    })
                    .into_any_element()
            })
            .collect();
        div()
            .id(self.id)
            .role(Role::TabList)
            .when(self.fill, |d| d.w_full())
            .child(motion::highlighted(
                &key,
                h_flex().gap(px(2.)).when(self.fill, |row| row.w_full()),
                tabs,
                Some(self.selected),
                |d| d.rounded(px(6.)).bg(c.sel),
                window,
                cx,
            ))
    }
}
