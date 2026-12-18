use gpui::{
    Anchor, AnyElement, App, Context, Entity, Hsla, InteractiveElement as _, IntoElement,
    MouseButton, ParentElement as _, Styled as _, Window, div, px, relative,
};
use moonglass::base::Selectable as _;
use moonglass::base::slider::SliderState;
use moonglass::theme::{radius, text};
use moonglass::toast::{self, Toast, ToastKind};
use moonglass::{
    ActionMenu, ActiveTheme as _, Button, ButtonSize, Checkbox, Dialog, Dropdown, IconName,
    MenuEntry, MenuItem, Popover, Section, Slider, Switch, Tabs, TextArea, TextField, ThemeMode,
    Tone, chip, context_menu, dialog, h_flex, icon, meter, motion, setting_block, setting_row,
    v_flex,
};

use crate::{Gallery, Page};

pub const SAMPLE: &str = r#"# A config file, highlighted by moonglass's own lexer
[server]
name = "Moonglass"
port = 8080
online = true

[cache]
path = "/var/cache/moonglass"
size = 512
"#;

/// A titled group of examples laid out in a wrapping row.
fn group(title: &str, children: Vec<AnyElement>, cx: &mut Context<Gallery>) -> AnyElement {
    v_flex()
        .gap(px(6.))
        .child(moonglass::caption(title.to_owned(), cx).px_0())
        .child(h_flex().flex_wrap().gap(px(10.)).children(children))
        .into_any_element()
}

impl Gallery {
    pub fn render_page(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        match self.page {
            Page::Theme => self.theme_page(cx),
            Page::Buttons => self.buttons_page(cx),
            Page::Fields => self.fields_page(cx),
            Page::Controls => self.controls_page(cx),
            Page::Overlays => self.overlays_page(cx),
            Page::Feedback => self.feedback_page(cx),
            Page::Code => self.code_page(cx),
            Page::Icons => self.icons_page(window, cx),
        }
    }

    fn theme_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let modes = [ThemeMode::System, ThemeMode::Light, ThemeMode::Dark];
        let gallery = cx.entity();
        let mode = Tabs::new(
            "mode",
            vec!["System".into(), "Light".into(), "Dark".into()],
            modes.iter().position(|m| *m == self.mode).unwrap_or(0),
            move |ix, window, cx| {
                gallery.update(cx, |this, cx| {
                    this.mode = modes[ix];
                    this.apply_theme(window, cx);
                })
            },
        );
        let dark = self.theme_cards(true, cx);
        let light = self.theme_cards(false, cx);
        let c = cx.theme().colors;
        let swatches = [
            ("bg", c.bg),
            ("panel", c.panel),
            ("border", c.border),
            ("row", c.row),
            ("sel", c.sel),
            ("text", c.text),
            ("text2", c.text2),
            ("muted", c.muted),
            ("accent", c.accent),
            ("on_accent", c.on_accent),
            ("ok", c.ok),
            ("warn", c.warn),
            ("danger", c.danger),
        ]
        .map(|(name, color)| swatch(name, color, cx))
        .into();
        v_flex()
            .gap(px(20.))
            .child(h_flex().child(mode))
            .child(group("Dark themes", dark, cx))
            .child(group("Light themes", light, cx))
            .child(group("Palette", swatches, cx))
            .into_any_element()
    }

    /// A button per theme, drawn in that theme's own colors; picking one switches to its mode.
    fn theme_cards(&self, dark: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let (specs, picked) = if dark {
            (cx.theme().dark_themes.clone(), &self.dark)
        } else {
            (cx.theme().light_themes.clone(), &self.light)
        };
        let active = cx.theme().dark == dark;
        let accent = cx.theme().colors.accent;
        specs
            .into_iter()
            .map(|spec| {
                let p = spec.palette();
                let on = active && picked.as_ref() == spec.id;
                moonglass::base::Button::new(spec.id)
                    .selected(on)
                    .w(px(150.))
                    .h(px(84.))
                    .p(px(12.))
                    .flex_col()
                    .items_start()
                    .justify_between()
                    .rounded(radius::LG)
                    .border_1()
                    .border_color(if on { accent } else { p.border })
                    .bg(p.bg)
                    .text_color(p.text)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if dark {
                            this.dark = spec.id.into();
                            this.mode = ThemeMode::Dark;
                        } else {
                            this.light = spec.id.into();
                            this.mode = ThemeMode::Light;
                        }
                        this.apply_theme(window, cx);
                    }))
                    .child(spec.name)
                    .child(
                        h_flex().gap(px(5.)).children(
                            [p.accent, p.ok, p.warn, p.sel, p.muted]
                                .map(|color| div().size(px(14.)).rounded(px(7.)).bg(color)),
                        ),
                    )
                    .into_any_element()
            })
            .collect()
    }

    fn buttons_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let variants = vec![
            Button::new("primary").primary().label("Primary"),
            Button::new("outline").label("Outline"),
            Button::new("ghost").ghost().label("Ghost"),
            Button::new("danger").danger().label("Danger"),
        ];
        let sizes = vec![
            Button::new("xs").size(ButtonSize::Xs).label("Xs"),
            Button::new("sm").size(ButtonSize::Sm).label("Sm"),
            Button::new("md").size(ButtonSize::Md).label("Md"),
            Button::new("lg")
                .primary()
                .size(ButtonSize::Lg)
                .icon(IconName::Play)
                .label("Start"),
        ];
        let icons = vec![
            Button::new("download")
                .icon(IconName::Download)
                .label("Download"),
            Button::new("refresh")
                .icon(IconName::Refresh)
                .tooltip("Refresh"),
            Button::new("more")
                .ghost()
                .icon(IconName::More)
                .tooltip("More"),
            moonglass::copy_button("copy", |_| "moonglass".into(), cx).tooltip("Copy"),
        ];
        let states = vec![
            Button::new("selected").label("Selected").selected(true),
            Button::new("disabled").label("Disabled").disabled(true),
            Button::new("disabled-primary")
                .primary()
                .label("Disabled")
                .disabled(true),
            Button::new("loading").label("Loading").loading(true),
        ];
        let any = |buttons: Vec<Button>| {
            buttons
                .into_iter()
                .map(IntoElement::into_any_element)
                .collect()
        };
        v_flex()
            .gap(px(20.))
            .child(group("Variants", any(variants), cx))
            .child(group("Sizes", any(sizes), cx))
            .child(group("Icons", any(icons), cx))
            .child(group("States", any(states), cx))
            .into_any_element()
    }

    fn fields_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let port_is_bad = self.port.read(cx).value().parse::<u16>().is_err();
        let width = px(240.);
        Section::new()
            .row(setting_row(
                "Text field",
                Some("With a placeholder.".into()),
                TextField::new(&self.name).w(width),
                cx,
            ))
            .row(setting_row(
                "Search",
                Some("A leading icon and a button that clears the text.".into()),
                TextField::new(&self.search)
                    .leading(IconName::Search)
                    .clearable()
                    .w(width),
                cx,
            ))
            .row(setting_row(
                "Port",
                Some("Outlined in red until it is a number up to 65535.".into()),
                TextField::new(&self.port).invalid(port_is_bad).w(width),
                cx,
            ))
            .row(setting_row(
                "Disabled",
                None,
                TextField::new(&self.locked).disabled(true).w(width),
                cx,
            ))
            .row(setting_block(
                "Text area",
                Some("Monospace; grows with its text.".into()),
                TextArea::new(&self.arguments),
                cx,
            ))
            .into_any_element()
    }

    fn controls_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let gallery = cx.entity();
        let set_on = {
            let gallery = gallery.clone();
            move |on: bool, _: &mut Window, cx: &mut App| {
                gallery.update(cx, |this, cx| {
                    this.on = on;
                    cx.notify();
                })
            }
        };
        let tabs = |id: &'static str| {
            let gallery = gallery.clone();
            Tabs::new(
                id,
                vec!["Files".into(), "Members".into(), "History".into()],
                self.tab,
                move |ix, _, cx| {
                    gallery.update(cx, |this, cx| {
                        this.tab = ix;
                        cx.notify();
                    })
                },
            )
        };
        let dropdown = |id: &'static str| {
            let gallery = gallery.clone();
            Dropdown::new(
                id,
                [
                    ("never", "Never"),
                    ("daily", "Daily"),
                    ("weekly", "Weekly"),
                    ("monthly", "Monthly"),
                    ("yearly", "Yearly"),
                ]
                .map(|(value, label)| MenuItem::new(value, label))
                .into(),
                Some(self.choice.clone()),
                move |value, _, cx| {
                    gallery.update(cx, |this, cx| {
                        this.choice = value;
                        cx.notify();
                    })
                },
            )
        };
        let slider = |state: &Entity<SliderState>, name: &'static str| {
            let value = state.read(cx).value().to_string();
            h_flex()
                .gap(px(12.))
                .child(div().text_color(cx.theme().colors.muted).child(value))
                .child(Slider::new(state).accessible(name).w(px(220.)))
        };
        let volume = slider(&self.volume, "Volume");
        let range = slider(&self.range, "Hours");
        Section::new()
            .row(setting_row(
                "Switch",
                Some("Regular, large and disabled.".into()),
                h_flex()
                    .gap(px(12.))
                    .child(
                        Switch::new("switch", self.on)
                            .accessible("Switch")
                            .on_change(set_on.clone()),
                    )
                    .child(
                        Switch::new("switch-large", self.on)
                            .large()
                            .accessible("Large switch")
                            .on_change(set_on),
                    )
                    .child(
                        Switch::new("switch-disabled", true)
                            .accessible("Disabled switch")
                            .disabled(true),
                    ),
                cx,
            ))
            .row(setting_row(
                "Checkbox",
                None,
                h_flex()
                    .gap(px(16.))
                    .child(
                        Checkbox::new("checkbox", self.checked)
                            .label("Keep history")
                            .on_change(cx.listener(|this, on: &bool, _, cx| {
                                this.checked = *on;
                                cx.notify();
                            })),
                    )
                    .child(
                        Checkbox::new("checkbox-disabled", false)
                            .label("Disabled")
                            .disabled(true),
                    ),
                cx,
            ))
            .row(setting_row(
                "Tabs",
                Some("The arrow keys move between them.".into()),
                tabs("tabs").counts(vec!["42".into(), "3".into(), "".into()]),
                cx,
            ))
            .row(setting_block(
                "Filled tabs",
                Some("Share the full width.".into()),
                tabs("tabs-fill").fill(),
                cx,
            ))
            .row(setting_row(
                "Slider",
                Some("Dragged, clicked or moved with the arrow keys.".into()),
                volume,
                cx,
            ))
            .row(setting_row("Range slider", None, range, cx))
            .row(setting_row("Dropdown", None, dropdown("dropdown"), cx))
            .row(setting_row(
                "Searchable dropdown",
                None,
                dropdown("dropdown-search").searchable(&self.filter),
                cx,
            ))
            .into_any_element()
    }

    fn overlays_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let c = cx.theme().colors;
        Section::new()
            .row(setting_row(
                "Dialog",
                Some("Closed by Escape, the backdrop or its buttons.".into()),
                Button::new("open-dialog")
                    .label("Open dialog")
                    .on_click(|_, window, cx| confirm().open(window, cx)),
                cx,
            ))
            .row(setting_row(
                "Action menu",
                None,
                ActionMenu::new(
                    "action-menu",
                    Button::new("action-menu-trigger")
                        .icon(IconName::More)
                        .tooltip("Actions"),
                    entries(),
                ),
                cx,
            ))
            .row(setting_row(
                "Popover",
                Some("A card with any content.".into()),
                Popover::new(
                    "popover",
                    Button::new("popover-trigger").label("Open popover"),
                    |popover, _, cx| {
                        let popover = popover.clone();
                        let muted = cx.theme().colors.muted;
                        v_flex()
                            .gap(px(8.))
                            .child("Share this project")
                            .child(
                                div()
                                    .text_color(muted)
                                    .line_height(relative(1.5))
                                    .child("Anyone with the link can open it."),
                            )
                            .child(
                                h_flex().justify_end().child(
                                    Button::new("popover-done")
                                        .primary()
                                        .label("Done")
                                        .on_click(move |_, window, cx| {
                                            popover.update(cx, |p, cx| p.dismiss(window, cx))
                                        }),
                                ),
                            )
                    },
                )
                .anchor(Anchor::TopRight)
                .w(px(260.)),
                cx,
            ))
            .row(setting_row(
                "Tooltip",
                None,
                Button::new("tooltip")
                    .label("Hover me")
                    .tooltip("One line of text"),
                cx,
            ))
            .row(setting_block(
                "Context menu",
                None,
                div()
                    .h(px(120.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(radius::MD)
                    .bg(c.row)
                    .text_color(c.muted)
                    .on_mouse_down(
                        MouseButton::Right,
                        |e: &gpui::MouseDownEvent, window, cx| {
                            context_menu::open(e.position, entries(), window, cx)
                        },
                    )
                    .child("Right-click here"),
                cx,
            ))
            .into_any_element()
    }

    fn feedback_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let c = cx.theme().colors;
        let undo = Button::new("toast-undo")
            .label("With a button")
            .on_click(|_, _, cx| {
                Toast::new(ToastKind::Info, "Project deleted")
                    .action("Undo", |_, cx| {
                        toast::show(ToastKind::Success, "Project restored", cx)
                    })
                    .show(cx)
            })
            .into_any_element();
        let toasts = [
            ("Success", ToastKind::Success, "Project created"),
            ("Info", ToastKind::Info, "An update is available"),
            ("Warning", ToastKind::Warning, "Memory is running low"),
            ("Error", ToastKind::Error, "Could not reach the server"),
        ]
        .map(|(label, kind, text)| {
            Button::new(label)
                .label(label)
                .on_click(move |_, _, cx| toast::show(kind, text, cx))
                .into_any_element()
        })
        .into_iter()
        .chain([undo])
        .collect();
        let tones = [
            ("Muted", Tone::Muted),
            ("Accent", Tone::Accent),
            ("Ok", Tone::Ok),
            ("Warn", Tone::Warn),
            ("Danger", Tone::Danger),
        ];
        let chips = tones
            .map(|(label, tone)| chip(label, tone, cx).into_any_element())
            .into();
        let meters = tones
            .iter()
            .enumerate()
            .map(|(i, (_, tone))| meter((i + 1) as f32 / tones.len() as f32, *tone, cx));
        let meters = v_flex()
            .w(px(320.))
            .gap(px(10.))
            .children(meters)
            .into_any_element();
        let spinner = motion::spinner(icon(IconName::Loader, c.accent).size(px(20.)), cx);
        let empty = moonglass::placeholder(
            IconName::Folder,
            "No files yet".into(),
            "Drop files here or create a new one.".into(),
            cx,
        );
        v_flex()
            .gap(px(20.))
            .child(group("Notifications", toasts, cx))
            .child(group("Chips", chips, cx))
            .child(group("Meters", vec![meters], cx))
            .child(group("Spinner", vec![spinner], cx))
            .child(group(
                "Empty state",
                vec![
                    div()
                        .w_full()
                        .h(px(200.))
                        .rounded(radius::LG)
                        .border_1()
                        .border_color(c.border)
                        .child(empty)
                        .into_any_element(),
                ],
                cx,
            ))
            .into_any_element()
    }

    fn code_page(&self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .h(px(360.))
            .rounded(radius::LG)
            .overflow_hidden()
            .border_1()
            .border_color(cx.theme().colors.border)
            .child(moonglass::code::CodeEditor::new(&self.editor))
            .into_any_element()
    }

    fn icons_page(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let c = cx.theme().colors;
        let cells: Vec<_> = IconName::ALL
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let hover = motion::hover(("icon", i), window, cx);
                let bg = if hover.on { c.row } else { c.row.opacity(0.) };
                let bg = motion::animate(("icon-bg", i), bg, window, cx);
                hover
                    .track(v_flex().id(("icon-cell", i)))
                    .w(px(124.))
                    .h(px(76.))
                    .items_center()
                    .justify_center()
                    .gap(px(8.))
                    .rounded(radius::MD)
                    .bg(bg)
                    .child(icon(*name, c.text).size(px(20.)))
                    .child(
                        div()
                            .text_size(text::CAPTION)
                            .text_color(c.muted)
                            .child(format!("{name:?}")),
                    )
            })
            .collect();
        h_flex()
            .flex_wrap()
            .gap(px(6.))
            .children(cells)
            .into_any_element()
    }
}

fn swatch(name: &'static str, color: Hsla, cx: &App) -> AnyElement {
    let theme = cx.theme();
    v_flex()
        .w(px(96.))
        .gap(px(4.))
        .child(
            div()
                .h(px(44.))
                .rounded(radius::MD)
                .border_1()
                .border_color(theme.colors.border)
                .bg(color),
        )
        .child(
            div()
                .font_family(theme.mono.clone())
                .text_size(text::CAPTION)
                .text_color(theme.colors.muted)
                .child(name),
        )
        .into_any_element()
}

fn entries() -> Vec<MenuEntry> {
    let say = |text: &'static str| {
        move |_: &mut Window, cx: &mut App| toast::show(ToastKind::Info, text, cx)
    };
    vec![
        MenuEntry::Caption("Project".into()),
        MenuEntry::action("Open folder", say("Open folder")).icon(IconName::Folder),
        MenuEntry::action("Rename", say("Rename")).icon(IconName::Pencil),
        MenuEntry::action("Show details", say("Show details"))
            .icon(IconName::Eye)
            .checked(true),
        MenuEntry::action("Unavailable", say("Unavailable"))
            .icon(IconName::Lock)
            .disabled(true),
        MenuEntry::Separator,
        MenuEntry::action("Delete", say("Delete"))
            .icon(IconName::Trash)
            .danger(),
    ]
}

fn confirm() -> Dialog {
    Dialog::new("Delete this project?", |_, cx| {
        let c = cx.theme().colors;
        let button = |id: &'static str, label: &'static str| {
            Button::new(id)
                .size(ButtonSize::Md)
                .label(label)
                .on_click(|_, window, cx| dialog::close(window, cx))
        };
        v_flex()
            .p(px(20.))
            .gap(px(8.))
            .child(
                div()
                    .text_size(text::HEADING)
                    .font_weight(moonglass::W_HEAVY)
                    .child("Delete this project?"),
            )
            .child(
                div()
                    .text_color(c.muted)
                    .line_height(relative(1.5))
                    .child("Its files and settings go with it."),
            )
            .child(
                h_flex()
                    .mt(px(12.))
                    .justify_end()
                    .gap(px(8.))
                    .child(button("cancel", "Cancel"))
                    .child(button("delete", "Delete").danger()),
            )
    })
}
