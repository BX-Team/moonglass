<div align="center">

# moonglass

BX Team's design system for [gpui](https://github.com/zed-industries/zed) apps — themes, window chrome, components and motion in one crate.

[![discord](https://cdn.jsdelivr.net/npm/@intergrav/devins-badges@3/assets/cozy/social/discord-plural_vector.svg)](https://discord.gg/qNyybSSPm5)
[![github](https://cdn.jsdelivr.net/npm/@intergrav/devins-badges@3/assets/cozy/available/github_vector.svg)](https://github.com/BX-Team/moonglass)
[![documentation](https://cdn.jsdelivr.net/npm/@intergrav/devins-badges@3/assets/cozy/documentation/generic_vector.svg)](https://docs.rs/moonglass)

</div>

## 🖼️ Showcase

<table>
  <tr>
    <td width="50%"><img src=".github/showcase/gallery-dark.png" alt="Controls in the Graphite theme" /></td>
    <td width="50%"><img src=".github/showcase/gallery-light.png" alt="Fields in the Day theme" /></td>
  </tr>
</table>

The gallery shows every component in every theme; a page name opens it there:

```bash
cargo run --example gallery
cargo run --example gallery -- icons
```

## ✨ Features

- **Themes** — Graphite, Night, Moss, Ember, Day and Paper, plus your own; light, dark or system mode with a smooth fade between them.
- **Components** — buttons, fields, sliders, switches, checkboxes, tabs, dropdowns, menus, popovers, setting rows, chips and icons.
- **Dialogs and context menus** — opened with one call; focus, Escape and the closing animation are handled for you.
- **Notifications** — success, info, warning and error, with an optional button; they wait while the pointer is over them.
- **Window chrome** — a title bar, window buttons and resize edges for windows that draw their own frame.
- **Code editor** — a themed editor with highlighting for TOML, JSON, YAML and similar configs.
- **Motion** — hover, entrance and selection animations that respect reduced motion.
- **Keyboard and screen readers** — menus, tabs and sliders work from the keyboard, and controls have accessible names.

## 📦 Installation

```toml
[dependencies]
moonglass = "1.0.0"
gpui = "=0.3.0"
```

moonglass pins gpui exactly, so keep your version equal to its own. GPUI Base, the platform and the web backend are re-exported as `moonglass::base`, `moonglass::platform` and `moonglass::web`.

On **Linux** gpui also needs its system libraries: Wayland, X11, xkbcommon, Vulkan and fontconfig.

## 🚀 Usage

Open a window:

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
        moonglass::open_window(options, cx, |window, cx| MyApp::view(window, cx))
            .detach_and_log_err(cx);
    });
```

The root view calls `moonglass::theme::tick(window, cx)` first thing in `render`, and draws `moonglass::toast::render(16., window, cx)` last to show notifications. An app with its own assets looks there first, then in `moonglass::Assets`.

Open a dialog, a context menu or a notification from any handler:

```rust
use moonglass::toast::{Toast, ToastKind};
use moonglass::{Dialog, MenuEntry, context_menu, dialog};

Dialog::new("Rename project", move |_, _| view.clone()).open(window, cx);
dialog::close(window, cx);

context_menu::open(event.position, vec![MenuEntry::action("Rename", rename)], window, cx);

Toast::new(ToastKind::Info, "Project deleted").action("Undo", restore).show(cx);
```

Dialogs and context menus need a window opened by `moonglass::open_window`, or a `moonglass::base::Root` around your view.

## 🏷️ Versions

moonglass follows semantic versioning for its own API. gpui is still 0.x, so an upgrade that changes its API comes in a minor release and is named in the notes. Depend on `~1.0` to get fixes only.

## 🔨 Developing

To try local changes in an app, point it at your checkout in the app's `.cargo/config.toml`:

```toml
[patch.crates-io]
moonglass = { path = "../moonglass" }
```

Before opening a pull request, run what CI checks:

```bash
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

## 🤝 Contributing

Ideas, bug reports and pull requests are welcome in [Issues](https://github.com/BX-Team/moonglass/issues) or on [Discord](https://discord.gg/qNyybSSPm5).

## ⚖️ License

This project is licensed under the GPL-3.0-or-later License — see the [LICENSE](LICENSE) file for details.

## 💛 Credits

- [zed-industries/zed](https://github.com/zed-industries/zed): Home of the [gpui](https://www.gpui.rs) GPU-accelerated UI framework moonglass is built on.
- [longbridge/gpui-kit](https://github.com/longbridge/gpui-kit): GPUI Base, the behavior under the components: text input, popovers, focus, scrollbars.
- [BX-Team/Riven](https://github.com/BX-Team/Riven) and [BX-Team/Nyx](https://github.com/BX-Team/Nyx): The apps moonglass was made for.
