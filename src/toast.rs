use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, App, ClipboardItem, Global, InteractiveElement as _, IntoElement,
    ParentElement as _, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Task,
    Window, div, px, relative,
};

use crate::theme::{ActiveTheme as _, Elevation, radius};
use crate::{Button, ButtonSize, IconName, UiText as _, h_flex, icon, motion, v_flex};

/// How many notifications stay on screen; older ones go first.
const VISIBLE: usize = 4;
const WIDTH: f32 = 360.;
/// The height of the buttons, which text and icon line up with.
const LINE: f32 = 28.;
/// Long enough to read the text and decide on its button.
const ACTION_LIFETIME: Duration = Duration::from_secs(10);
const COPIED: Duration = Duration::from_millis(1500);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Info,
    Warning,
    Error,
}

impl ToastKind {
    fn lifetime(self) -> Duration {
        match self {
            ToastKind::Success => Duration::from_secs(4),
            ToastKind::Info => Duration::from_secs(6),
            ToastKind::Warning => Duration::from_secs(8),
            ToastKind::Error => Duration::from_secs(10),
        }
    }
}

type OnAction = Rc<dyn Fn(&mut Window, &mut App)>;

/// A notification shown in the corner of the window for a while.
#[derive(Clone)]
pub struct Toast {
    kind: ToastKind,
    text: SharedString,
    action: Option<(SharedString, OnAction)>,
}

impl Toast {
    pub fn new(kind: ToastKind, text: impl Into<SharedString>) -> Self {
        Self {
            kind,
            text: text.into(),
            action: None,
        }
    }

    /// Adds a button such as "Undo" or "Retry", which also closes the notification.
    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        f: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some((label.into(), Rc::new(f)));
        self
    }

    pub fn show(self, cx: &mut App) {
        let now = cx.background_executor().now();
        let toasts = cx.default_global::<Toasts>();
        // One with an action stays apart: its button undoes its own change, not the earlier one.
        if self.action.is_none()
            && toasts.items.iter().any(|t| {
                t.toast.action.is_none() && t.toast.text == self.text && t.toast.kind == self.kind
            })
        {
            return;
        }
        toasts.serial += 1;
        let id = toasts.serial;
        let left = match self.action {
            Some(_) => ACTION_LIFETIME,
            None => self.kind.lifetime(),
        };
        toasts.items.push(Shown {
            id,
            toast: self,
            copied: false,
            left,
            timer: None,
        });
        if toasts.items.len() > VISIBLE {
            toasts.items.remove(0);
        }
        if !toasts.paused {
            run_timers(now, cx);
        }
        cx.refresh_windows();
    }
}

/// A notification on screen.
struct Shown {
    id: u64,
    toast: Toast,
    /// The text was just copied: the copy button shows a check for a moment.
    copied: bool,
    /// How long it stays, counted from the start of its timer.
    left: Duration,
    /// Absent while the pointer holds the stack open; dropping the task stops it.
    timer: Option<(Instant, Task<()>)>,
}

#[derive(Default)]
struct Toasts {
    items: Vec<Shown>,
    serial: u64,
    paused: bool,
}

impl Global for Toasts {}

/// Shows a notification that goes away by itself.
pub fn show(kind: ToastKind, text: impl Into<SharedString>, cx: &mut App) {
    Toast::new(kind, text).show(cx);
}

fn run_timers(now: Instant, cx: &mut App) {
    let idle: Vec<_> = cx
        .default_global::<Toasts>()
        .items
        .iter()
        .filter(|t| t.timer.is_none())
        .map(|t| (t.id, t.left))
        .collect();
    for (id, left) in idle {
        let task = cx.spawn(async move |cx| {
            cx.background_executor().timer(left).await;
            cx.update(|cx| dismiss(id, cx));
        });
        if let Some(t) = find(id, cx) {
            t.timer = Some((now, task));
        }
    }
}

/// Stops every countdown while the pointer is over the stack and resumes them after.
fn pause(paused: bool, cx: &mut App) {
    let now = cx.background_executor().now();
    let toasts = cx.default_global::<Toasts>();
    toasts.paused = paused;
    if !paused {
        run_timers(now, cx);
        return;
    }
    for t in &mut toasts.items {
        if let Some((since, _)) = t.timer.take() {
            t.left = t.left.saturating_sub(now.duration_since(since));
        }
    }
}

fn find(id: u64, cx: &mut App) -> Option<&mut Shown> {
    cx.default_global::<Toasts>()
        .items
        .iter_mut()
        .find(|t| t.id == id)
}

/// Copies a notification's text and confirms it on its copy button.
fn copy(id: u64, cx: &mut App) {
    let Some(shown) = find(id, cx) else {
        return;
    };
    shown.copied = true;
    let text = shown.toast.text.to_string();
    cx.write_to_clipboard(ClipboardItem::new_string(text));
    cx.spawn(async move |cx| {
        cx.background_executor().timer(COPIED).await;
        cx.update(|cx| {
            if let Some(t) = find(id, cx) {
                t.copied = false;
                cx.refresh_windows();
            }
        });
    })
    .detach();
    cx.refresh_windows();
}

pub fn dismiss(id: u64, cx: &mut App) {
    let toasts = cx.default_global::<Toasts>();
    toasts.items.retain(|t| t.id != id);
    // The emptied stack is gone from under the pointer and won't report it leaving.
    toasts.paused &= !toasts.items.is_empty();
    cx.refresh_windows();
}

/// The notification stack, laid over the bottom right corner; `bottom` clears a bottom bar.
pub fn render(bottom: f32, window: &mut Window, cx: &mut App) -> AnyElement {
    let toasts: Vec<(u64, Toast, bool)> = cx
        .try_global::<Toasts>()
        .map(|t| {
            let shown = t.items.iter();
            shown.map(|t| (t.id, t.toast.clone(), t.copied)).collect()
        })
        .unwrap_or_default();
    if toasts.is_empty() {
        return div().into_any_element();
    }
    let theme = cx.theme();
    let (c, shadow) = (theme.colors, theme.shadow(Elevation::Toast));
    let items: Vec<AnyElement> = toasts
        .into_iter()
        .map(|(id, toast, copied)| {
            let (mark, color) = match toast.kind {
                ToastKind::Success => (IconName::Check, c.ok),
                ToastKind::Info => (IconName::Info, c.accent),
                ToastKind::Warning => (IconName::Alert, c.warn),
                ToastKind::Error => (IconName::Close, c.danger),
            };
            let card = h_flex()
                .id(("toast-card", id))
                .role(match toast.kind {
                    ToastKind::Error | ToastKind::Warning => Role::Alert,
                    ToastKind::Success | ToastKind::Info => Role::Status,
                })
                .aria_label(toast.text.clone())
                .w(px(WIDTH))
                .items_start()
                .gap(px(10.))
                .pl(px(12.))
                .pr(px(6.))
                .py(px(6.))
                .rounded(radius::LG)
                .border_1()
                .border_color(c.border)
                .bg(c.panel)
                .shadow(shadow.clone())
                .child(
                    h_flex()
                        .h(px(LINE))
                        .flex_none()
                        .child(icon(mark, color).size(px(14.))),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .min_h(px(LINE))
                        .justify_center()
                        .child(
                            div()
                                .py(px(4.))
                                .line_height(relative(1.45))
                                .child(toast.text.clone()),
                        ),
                )
                .when_some(toast.action, |row, (label, f)| {
                    row.child(
                        Button::new(("toast-action", id as usize))
                            .ghost()
                            .size(ButtonSize::Xs)
                            .label(label)
                            .on_click(move |_, window, cx| {
                                dismiss(id, cx);
                                f(window, cx);
                            }),
                    )
                })
                .when(toast.kind == ToastKind::Error, |row| {
                    row.child(
                        Button::new(("toast-copy", id as usize))
                            .ghost()
                            .size(ButtonSize::Xs)
                            .icon(if copied {
                                IconName::Check
                            } else {
                                IconName::Copy
                            })
                            .tooltip(crate::labels(cx).copy.clone())
                            .on_click(move |_, _, cx| copy(id, cx)),
                    )
                })
                .child(
                    Button::new(("toast-close", id as usize))
                        .ghost()
                        .size(ButtonSize::Xs)
                        .icon(IconName::Close)
                        .tooltip(crate::labels(cx).close.clone())
                        .on_click(move |_, _, cx| dismiss(id, cx)),
                );
            motion::enter(("toast", id as usize), card, -6., window, cx)
        })
        .collect();
    v_flex()
        .id("toasts")
        .absolute()
        .right(px(16.))
        .bottom(px(bottom))
        .gap(px(8.))
        .items_end()
        .ui_text(cx)
        .occlude()
        .on_hover(|over, _, cx| pause(*over, cx))
        .children(items)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;

    #[gpui::test]
    fn a_hovered_stack_keeps_the_time_it_had_left(cx: &mut TestAppContext) {
        let count =
            |cx: &mut TestAppContext| cx.update(|cx| cx.default_global::<Toasts>().items.len());
        let wait = |seconds, cx: &mut TestAppContext| {
            cx.executor().advance_clock(Duration::from_secs(seconds));
            cx.run_until_parked();
        };
        cx.update(|cx| show(ToastKind::Success, "Saved", cx));
        wait(3, cx);
        cx.update(|cx| pause(true, cx));
        wait(60, cx);
        assert_eq!(count(cx), 1);
        cx.update(|cx| pause(false, cx));
        assert_eq!(count(cx), 1);
        wait(2, cx);
        assert_eq!(count(cx), 0);
    }
}
