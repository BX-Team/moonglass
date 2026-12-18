# moonglass

BX Team's design system for [gpui](https://github.com/zed-industries/zed) apps: theme, window chrome, components and motion on `gpui` (pinned with `=`) and `gpui-base`. It also re-exports the platform crates, so apps get `application`, `init` and `open_window` from here. Used by Riven and Nyx.

## Architecture

| Module | Responsibility |
| ------ | -------------- |
| `src/style/` | `theme` (palettes, `radius`, `text`, elevation), `typography`, `motion`, `icon` and the embedded `assets`. |
| `src/controls/` | What the user operates: buttons, fields, dropdowns, sliders, tabs, the code editor. |
| `src/layout/` | Window chrome, navigation rows, setting sections, chips, scrollbars. |
| `src/overlays/` | What floats above the window: dialogs, menus, popovers, toasts, tooltips. `host` keeps the open dialog and context menu of each window. |
| `src/labels.rs` | `Labels`, the few words the components show on their own. |
| `examples/gallery/` | Every component in every theme. |

- The groups are private; the public API is what `src/lib.rs` re-exports. Apps write `moonglass::Button`, never a group's path.
- A new component gets a module in its group, a re-export in `lib.rs` and a place in the gallery; a new look or state of an existing one is shown there too.
- Behavior (focus, keyboard, accessibility roles) comes from `gpui-base` where it has the component; moonglass adds the look.
- Nothing app-specific: no routes, app state or `rust_i18n`.
- Colors come from `cx.theme().colors`, corners and text sizes from `theme::radius` and `theme::text`; no hex outside `theme.rs`.
- Animations go through `motion`, which honors reduced motion.
- Popovers, dialogs and tooltips paint outside the view tree, so they set `ui_text(cx)` again.
- Every icon in `assets/icons` has an `IconName` variant, a place in `IconName::ALL` and an `icons!` entry; the test only sees icons listed in `ALL`.

## Commands

```bash
cargo run --example gallery              # every component
cargo run --example gallery -- overlays  # open on one page
cargo fmt
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

`nix develop` gives the toolchain and the gpui system libraries. CI runs `cargo fmt --all --check`, clippy and the tests on Linux, Windows and macOS, so a `cfg`-gated branch must compile on all three.

## Working on Tasks

- If the message is a question, investigate and answer only. Edit files only when asked to fix or implement.
- Stay within the scope of the request. Mention related problems you notice instead of fixing them.
- Fix the cause, not the symptom. No special-case constants or hardcoded lists to make one case work.
- When a change can't be verified without running the app, say so.
- Trust the user's reports about what they observed in the running app.
- Don't edit `CLAUDE.md` or `AGENTS.md` unless asked. Decisions, plans and progress don't belong in them.

## Code Guidelines

### Comments

- NO file-header banners and NO divider comments (`// --- helpers ---`).
- Avoid inline comments. Add one only where the code is genuinely non-obvious: a footgun, a wire-format quirk, a reason a thing is done backwards. One line, two at most.
- Why a thing is done this way, or the trap it avoids, is that one short comment at the code, not a paragraph and not an entry here.
- Doc comments on public items are fine; keep them to a sentence.

### Style

- rustfmt is the source of truth — never hand-format against it.
- Match the builder idiom of the component you are editing.
- The crate is published: a change that breaks its public API needs a `!` in the commit title, and `README.md` has to keep matching the API.

### User-facing strings

Words come from the caller. The few a component needs on its own are English defaults in `Labels`, which apps replace through `set_labels`.

### Testing

Tests live next to the code in `#[cfg(test)]` modules. Anything that needs a window uses `#[gpui::test]` and calls `crate::init` first. One test per real trap, not one per function.

## Bash Guidelines

- Don't pipe output through `head`/`tail`/`less` to truncate — use tool-native flags (`git log -n 10`, `cargo clippy --message-format=short`). Read the full output.
- Don't create scratch files (scripts, notes) unless asked.
- When given failures, just fix them — don't argue about who introduced them.
