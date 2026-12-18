use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement, Pixels, RenderOnce, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Window, div, px, relative,
};
use gpui_base::{Selectable, StyledExt as _};

use super::{IconName, W_HEAVY, icon, motion, tooltip};
use crate::theme::{ActiveTheme as _, radius, text};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonSize {
    /// 28 px: close and remove buttons inside panels.
    Xs,
    /// 30 px: toolbars, settings controls, sidebar icon buttons.
    #[default]
    Sm,
    /// 38 px: buttons in popovers and dialogs.
    Md,
    /// 44 px: Play.
    Lg,
}

impl ButtonSize {
    fn height(self) -> f32 {
        match self {
            Self::Xs => 28.,
            Self::Sm => 30.,
            Self::Md => 38.,
            Self::Lg => 44.,
        }
    }

    fn padding(self) -> f32 {
        match self {
            Self::Xs => 8.,
            Self::Sm => 12.,
            Self::Md => 16.,
            Self::Lg => 30.,
        }
    }

    fn radius(self) -> Pixels {
        match self {
            Self::Xs | Self::Sm => radius::SM,
            Self::Md | Self::Lg => radius::MD,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Variant {
    Primary,
    Danger,
    Outline,
    Ghost,
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A button drawn the way the design draws them, on top of gpui-base's behavior.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    base: gpui_base::Button,
    style: StyleRefinement,
    variant: Variant,
    size: ButtonSize,
    icon: Option<IconName>,
    label: Option<SharedString>,
    children: Vec<AnyElement>,
    tooltip: Option<SharedString>,
    selected: bool,
    /// Set by the popover this button opens, and only then.
    open: Option<bool>,
    disabled: bool,
    loading: bool,
    on_click: Option<ClickHandler>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>) -> Self {
        let id = id.into();
        Self {
            base: gpui_base::Button::new(id.clone()),
            id,
            style: StyleRefinement::default(),
            variant: Variant::Outline,
            size: ButtonSize::Sm,
            icon: None,
            label: None,
            children: Vec::new(),
            tooltip: None,
            selected: false,
            open: None,
            disabled: false,
            loading: false,
            on_click: None,
        }
    }

    pub fn primary(mut self) -> Self {
        self.variant = Variant::Primary;
        self
    }

    /// A filled red button for actions that destroy something.
    pub fn danger(mut self) -> Self {
        self.variant = Variant::Danger;
        self
    }

    pub fn outline(mut self) -> Self {
        self.variant = Variant::Outline;
        self
    }

    pub fn ghost(mut self) -> Self {
        self.variant = Variant::Ghost;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Hover text; icon-only buttons also get it as their accessible name.
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Swaps the icon for a spinner and ignores clicks while work runs.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

impl Selectable for Button {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }

    fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    fn is_open(&self) -> bool {
        self.open.unwrap_or(false)
    }
}

impl Styled for Button {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Button {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = cx.theme().colors;
        let size = self.size;
        let square = self.label.is_none() && self.children.is_empty();
        let primary = matches!(self.variant, Variant::Primary | Variant::Danger);
        let disabled = self.disabled || self.loading;
        let enabled = !disabled;
        let selected = self.selected || self.open == Some(true);
        let key = format!("button:{}", self.id);
        let hover = motion::hover(SharedString::from(format!("{key}:hover")), window, cx);
        let hovered = hover.on && enabled;
        let fg = match self.variant {
            Variant::Primary => c.on_accent,
            Variant::Danger => gpui::white(),
            _ if selected || hovered => c.text,
            Variant::Outline if !square => c.text,
            _ => c.muted,
        };
        let bg = match self.variant {
            Variant::Primary => c.accent,
            Variant::Danger => c.danger,
            _ if selected => c.sel,
            _ if hovered => c.row,
            _ => c.row.opacity(0.),
        };
        let fg = motion::animate(SharedString::from(format!("{key}:fg")), fg, window, cx);
        let bg = motion::animate(SharedString::from(format!("{key}:bg")), bg, window, cx);
        let turns = (self.icon == Some(IconName::Refresh)).then(|| {
            window.use_keyed_state(SharedString::from(format!("{key}:turns")), cx, |_, _| 0u64)
        });
        let turn = turns.as_ref().map_or(0, |t| *t.read(cx));
        let base = match self.on_click {
            Some(f) => self.base.on_click(move |e, window, cx| {
                if let Some(turns) = &turns {
                    turns.update(cx, |n, cx| {
                        *n += 1;
                        cx.notify();
                    });
                }
                f(e, window, cx)
            }),
            None => self.base,
        };
        let lift = motion::animate(
            SharedString::from(format!("{key}:lift")),
            if primary && hovered { 0.88 } else { 1. },
            window,
            cx,
        );

        hover
            .track(base)
            .disabled(disabled)
            .selected(selected)
            .when_some(self.open, |b, open| b.aria_expanded(open))
            .when_some(self.tooltip.clone().filter(|_| square), |b, t| {
                b.accessibility_label(t)
            })
            .h(px(size.height()))
            .line_height(relative(1.4))
            .flex_none()
            .gap(px(8.))
            .rounded(size.radius())
            .text_color(fg)
            .bg(bg)
            .map(|b| {
                if square {
                    b.w(px(size.height()))
                } else {
                    b.px(px(size.padding()))
                }
            })
            .map(|b| match self.variant {
                Variant::Primary | Variant::Danger => b
                    .opacity(lift)
                    .font_weight(if size == ButtonSize::Lg {
                        W_HEAVY
                    } else {
                        FontWeight::BOLD
                    })
                    .when(size == ButtonSize::Lg, |b| b.text_size(text::HEADING)),
                Variant::Outline => b.border_1().border_color(c.border),
                Variant::Ghost => b,
            })
            .when(enabled, |b| {
                b.cursor_pointer()
                    .active(|s| if primary { s.opacity(0.8) } else { s.bg(c.sel) })
            })
            .when(self.disabled, |b| b.opacity(0.5))
            .when(self.loading, |b| {
                b.child(motion::spinner(icon(IconName::Loader, fg), cx))
            })
            .focus_visible(|s| s.border_1().border_color(c.accent))
            // Over an open popover the tooltip would cover its content.
            .when_some(self.tooltip.filter(|_| self.open != Some(true)), |b, t| {
                b.tooltip(tooltip(t))
            })
            .when_some(self.icon.filter(|_| !self.loading), |b, name| {
                b.child(motion::turn(&key, turn, icon(name, fg), cx))
            })
            .when_some(self.label, |b, l| b.child(div().child(l)))
            .children(self.children)
            .refine_style(&self.style)
    }
}
