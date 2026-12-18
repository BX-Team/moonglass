# moonglass

BX Team's design system for [gpui](https://github.com/zed-industries/zed). The look is its own;
behavior that is hard to get right — text input with IME, popover placement, focus traps, scrollbars —
comes from [GPUI Base](https://github.com/longbridge/gpui-kit), which has no look of its own.
It is the look shared by [Riven](https://github.com/BX-Team/Riven) and [Nyx](https://github.com/BX-Team/Nyx).

- `theme`: a thirteen-color `Palette`, six built-in themes (Graphite, Night, Moss, Ember, Day, Paper), app-registered themes, light/dark/system mode with a 260 ms fade; shared corner radii, text sizes and shadows.
- `TitleBar` and resize edges for windows that draw their own frame.
- Components: `Button`, `Tabs`, `Switch`, `TextField`, `TextArea`, `Slider`, `Dropdown`, `ActionMenu`, `Popover`, `Dialog`, context menus, `Section` + `setting_row`, `nav_row`, `placeholder`, `copy_button`, toasts.
- `code`: a small lexer for TOML/JSON/YAML and a themed `CodeEditor`.
- `motion`: hover, color and position transitions, entrances, a gliding selection highlight; all respect reduced motion.

```toml
[dependencies]
moonglass = "1.0.0"
gpui = "=0.3.0"
```

moonglass pins the official gpui exactly; keep the app's pin equal to moonglass's.
Naming the dependency `gpui` lets gpui's macros (`actions!`, derives) resolve. GPUI Base, the
platform and the web backend are re-exported as `moonglass::base`, `moonglass::platform` and
`moonglass::web`.

```rust
use gpui::*;

moonglass::application()
    .with_assets(moonglass::Assets)
    .run(|cx| {
        moonglass::init(cx);
        let options = WindowOptions {
            app_id: Some("my-app".into()),
            ..moonglass::chrome::window_options()
        };
        // The root view calls `moonglass::theme::tick(window, cx)` first thing in `render`.
        moonglass::open_window(options, cx, |window, cx| MyApp::view(window, cx))
            .detach_and_log_err(cx);
    });
```

Dialogs and context menus open from any handler that has the window; moonglass draws them over the
app, moves focus in and back, and fades them out:

```rust
use moonglass::{Dialog, MenuEntry, context_menu, dialog};

Dialog::new("Rename project", move |_, _| view.clone()).width(px(420.)).open(window, cx);
dialog::close(window, cx);
context_menu::open(event.position, vec![MenuEntry::action("Rename", rename)], window, cx);
```

They need the root that `moonglass::open_window` puts around the app's view, or a
`moonglass::base::Root` made by hand.

To see every component in every theme, run the gallery; a page name opens it there:

```bash
nix develop --command cargo run --example gallery
nix develop --command cargo run --example gallery -- icons
```

An app with its own assets chains them: try its own source, then `moonglass::Assets`.

## Versions

moonglass follows semantic versioning for its own API: a breaking change to it is a major release.
gpui is still 0.x and is part of what an app writes against, so a gpui upgrade that changes its API
comes in a minor release, named in the notes. Depend on `~1.0` to get fixes only.

Releases are cut by the BX Team bot: it keeps a `chore(release)` pull request with the next version
and notes, and merging it tags the commit and publishes the crate. A breaking change is marked `!`
in the commit title; a gpui upgrade is `feat(gpui):` without it.

## Developing next to an app

Point the app at a local checkout without committing it, in the app's `.cargo/config.toml`:

```toml
[patch.crates-io]
moonglass = { path = "../moonglass" }
```

## License

GPL-3.0-or-later.
