use gpui::{App, Global, SharedString};

/// The few words the components show on their own, in the app's language; start from `default()`.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Labels {
    /// The tooltip of a text field's clear button.
    pub clear: SharedString,
    /// The tooltip of a notification's copy button.
    pub copy: SharedString,
    /// The tooltip of a notification's close button and the name of the window's.
    pub close: SharedString,
    pub minimize: SharedString,
    pub maximize: SharedString,
    /// The name of the maximize button while the window is maximized.
    pub restore: SharedString,
}

impl Default for Labels {
    fn default() -> Self {
        Self {
            clear: "Clear".into(),
            copy: "Copy".into(),
            close: "Close".into(),
            minimize: "Minimize".into(),
            maximize: "Maximize".into(),
            restore: "Restore".into(),
        }
    }
}

impl Global for Labels {}

/// Replaces the labels, such as after the app's language changes.
pub fn set_labels(labels: Labels, cx: &mut App) {
    cx.set_global(labels);
    cx.refresh_windows();
}

pub(crate) fn labels(cx: &App) -> &Labels {
    cx.global::<Labels>()
}
