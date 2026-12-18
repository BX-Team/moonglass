use std::rc::Rc;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, Styled as _, Window, div, px, relative,
};

use super::{h_flex, motion};
use crate::theme::{ActiveTheme as _, radius, text};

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
        let total = self.labels.len();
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
                    .track(gpui_base::Tab::new(SharedString::from(format!("tab-{i}"))))
                    .accessibility_label(label.clone())
                    .set_position(i + 1, total)
                    .selected(on)
                    .h(px(28.))
                    .line_height(relative(1.4))
                    .px(px(12.))
                    .when(self.fill, |b| b.flex_1().justify_center())
                    .rounded(radius::SM)
                    .cursor_pointer()
                    .gap(px(6.))
                    .text_color(fg)
                    .focus_visible(|s| s.border_1().border_color(c.accent))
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
                                .text_size(text::CAPTION)
                                .text_color(c.muted)
                                .child(n),
                        )
                    })
                    .into_any_element()
            })
            .collect();
        gpui_base::Tabs::new(self.id)
            .when(self.fill, |d| d.w_full())
            .child(motion::highlighted(
                &key,
                h_flex().gap(px(2.)).when(self.fill, |row| row.w_full()),
                tabs,
                Some(self.selected),
                |d| d.rounded(radius::SM).bg(c.sel),
                window,
                cx,
            ))
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext as _, Context, Render, TestAppContext};

    use super::*;

    struct Page {
        selected: usize,
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let page = cx.entity();
            Tabs::new(
                "tabs",
                vec!["One".into(), "Two".into(), "Three".into()],
                self.selected,
                move |i, _, cx| page.update(cx, |p, _| p.selected = i),
            )
        }
    }

    #[gpui::test]
    fn arrows_move_between_tabs_inside_the_highlight(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let mut page = None;
        let (_, cx) = cx.add_window_view(|window, cx| {
            let view = cx.new(|_| Page { selected: 0 });
            page = Some(view.clone());
            gpui_base::Root::new(view, window, cx)
        });
        let page = page.unwrap();
        cx.run_until_parked();
        // The list picks its tab stop on the frame after the first.
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("tab right enter");
        // gpui activates the focused element when the key is released.
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
        });
        assert_eq!(page.read_with(cx, |p, _| p.selected), 1);
    }
}
