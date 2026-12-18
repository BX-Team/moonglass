//! Every moonglass component in a window: `cargo run --example gallery -- [page]`.

mod pages;

use gpui::{
    AnyElement, App, AppContext as _, Bounds, Context, Entity, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled as _, TaskExt as _, Window, WindowBounds,
    WindowOptions, div, px, size,
};
use moonglass::base::input::{EditorState, InputState, TextareaState};
use moonglass::base::slider::SliderState;
use moonglass::code::{self, Flavor};
use moonglass::{
    ActiveTheme as _, Button, ButtonSize, IconName, ThemeMode, TitleBar, UiText as _, h_flex, icon,
    motion, theme, toast, v_flex,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Theme,
    Buttons,
    Fields,
    Controls,
    Overlays,
    Feedback,
    Code,
    Icons,
}

impl Page {
    const ALL: [Self; 8] = [
        Self::Theme,
        Self::Buttons,
        Self::Fields,
        Self::Controls,
        Self::Overlays,
        Self::Feedback,
        Self::Code,
        Self::Icons,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::Theme => "Theme",
            Self::Buttons => "Buttons",
            Self::Fields => "Fields",
            Self::Controls => "Controls",
            Self::Overlays => "Overlays",
            Self::Feedback => "Feedback",
            Self::Code => "Code",
            Self::Icons => "Icons",
        }
    }

    fn icon(self) -> IconName {
        match self {
            Self::Theme => IconName::Sun,
            Self::Buttons => IconName::Play,
            Self::Fields => IconName::Pencil,
            Self::Controls => IconName::Settings,
            Self::Overlays => IconName::LayoutDashboard,
            Self::Feedback => IconName::Activity,
            Self::Code => IconName::Code,
            Self::Icons => IconName::LayoutGrid,
        }
    }
}

pub struct Gallery {
    page: Page,
    scroll: ScrollHandle,
    mode: ThemeMode,
    dark: SharedString,
    light: SharedString,
    name: Entity<InputState>,
    search: Entity<InputState>,
    locked: Entity<InputState>,
    port: Entity<InputState>,
    arguments: Entity<TextareaState>,
    editor: Entity<EditorState>,
    filter: Entity<InputState>,
    on: bool,
    checked: bool,
    tab: usize,
    choice: SharedString,
    volume: Entity<SliderState>,
    range: Entity<SliderState>,
}

impl Gallery {
    fn new(page: Page, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let port = cx.new(|cx| InputState::new(window, cx).default_value("80800"));
        let filter = cx.new(|cx| InputState::new(window, cx).placeholder("Filter"));
        let volume = cx.new(|_| SliderState::new().max(100.).default_value(60.));
        let range = cx.new(|_| SliderState::new().max(24.).default_value(9. ..18.));
        for slider in [&volume, &range] {
            cx.observe(slider, |_, _, cx| cx.notify()).detach();
        }
        cx.observe(&port, |_, _, cx| cx.notify()).detach();
        cx.observe(&filter, |_, _, cx| cx.notify()).detach();
        cx.observe_window_appearance(window, |this, window, cx| this.apply_theme(window, cx))
            .detach();
        let mut this = Self {
            page,
            scroll: ScrollHandle::new(),
            mode: ThemeMode::System,
            dark: theme::DARK[0].id.into(),
            light: theme::LIGHT[0].id.into(),
            name: cx.new(|cx| InputState::new(window, cx).placeholder("Project name")),
            search: cx.new(|cx| InputState::new(window, cx).default_value("report")),
            locked: cx.new(|cx| InputState::new(window, cx).default_value("Cannot be changed")),
            port,
            arguments: moonglass::textarea("--verbose\n--output build".into(), (2, 8), window, cx),
            editor: code::editor(Flavor::Toml, pages::SAMPLE, false, window, cx),
            filter,
            on: true,
            checked: true,
            tab: 0,
            choice: "weekly".into(),
            volume,
            range,
        };
        this.apply_theme(window, cx);
        this
    }

    fn apply_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        theme::apply(self.mode, &self.dark, &self.light, Some(window), cx);
        cx.notify();
    }

    fn render_nav(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let c = cx.theme().colors;
        let rows: Vec<AnyElement> = Page::ALL
            .into_iter()
            .map(|page| {
                let active = page == self.page;
                let ink = if active { c.text } else { c.muted };
                moonglass::nav_row(page.name(), active, window, cx)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.page = page;
                        this.scroll = ScrollHandle::new();
                        cx.notify();
                    }))
                    .child(icon(page.icon(), ink))
                    .child(page.name())
                    .into_any_element()
            })
            .collect();
        let selected = Page::ALL.iter().position(|p| *p == self.page);
        v_flex()
            .w(px(200.))
            .h_full()
            .flex_none()
            .p(px(10.))
            .bg(c.panel)
            .border_r_1()
            .border_color(c.border)
            .child(moonglass::caption("Components", cx))
            .child(motion::highlighted(
                "gallery-nav",
                v_flex().gap(px(2.)),
                rows,
                selected,
                |d| d.rounded(theme::radius::SM).bg(c.sel),
                window,
                cx,
            ))
            .child(div().flex_1())
            .child(
                div()
                    .px(px(8.))
                    .text_size(theme::text::CAPTION)
                    .text_color(c.muted)
                    .child(format!("moonglass {}", moonglass::VERSION)),
            )
    }

    fn render_title(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let dark = cx.theme().dark;
        TitleBar::new("moonglass gallery").actions(
            Button::new("toggle-mode")
                .ghost()
                .size(ButtonSize::Xs)
                .icon(if dark { IconName::Sun } else { IconName::Moon })
                .tooltip(if dark { "Light theme" } else { "Dark theme" })
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.mode = if dark {
                        ThemeMode::Light
                    } else {
                        ThemeMode::Dark
                    };
                    this.apply_theme(window, cx);
                })),
        )
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        theme::tick(window, cx);
        let c = cx.theme().colors;
        let page = self.render_page(window, cx);
        let content = div()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(
                div()
                    .id(self.page.name())
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(
                        v_flex()
                            .w_full()
                            .max_w(px(860.))
                            .p(px(24.))
                            .gap(px(20.))
                            .child(
                                div()
                                    .text_size(px(22.))
                                    .font_weight(moonglass::W_HEAVY)
                                    .child(self.page.name()),
                            )
                            .child(page),
                    ),
            )
            .child(moonglass::scrollbar(&self.scroll));
        let body = h_flex()
            .size_full()
            .items_start()
            .child(self.render_nav(window, cx))
            .child(motion::enter(
                SharedString::from(format!("page:{}", self.page.name())),
                content,
                8.,
                window,
                cx,
            ));
        v_flex()
            .relative()
            .size_full()
            .bg(c.bg)
            .ui_text(cx)
            .child(self.render_title(cx))
            .child(div().flex_1().min_h_0().child(body))
            .child(toast::render(16., window, cx))
            .children(moonglass::chrome::resize_edges(window))
    }
}

fn main() {
    let wanted = std::env::args().nth(1).unwrap_or_default();
    let page = Page::ALL
        .into_iter()
        .find(|p| p.name().eq_ignore_ascii_case(&wanted))
        .unwrap_or(Page::Theme);
    moonglass::application()
        .with_assets(moonglass::Assets)
        .run(move |cx: &mut App| {
            moonglass::init(cx);
            cx.on_window_closed(|cx, _| cx.quit()).detach();
            let bounds = Bounds::centered(None, size(px(1080.), px(720.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(760.), px(480.))),
                app_id: Some("moonglass-gallery".into()),
                ..moonglass::chrome::window_options()
            };
            moonglass::open_window(options, cx, move |window, cx| {
                window.set_window_title("moonglass gallery");
                cx.new(|cx| Gallery::new(page, window, cx))
            })
            .detach_and_log_err(cx);
        });
}
