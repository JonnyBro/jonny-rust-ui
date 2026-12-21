# jonny-rust-ui

The shared look for my [gpui](https://gpui.rs) apps: color schemes, fonts, the
window frame and the widgets they have in common. Styled after
[shadcn/ui](https://ui.shadcn.com). Available in English, Russian and
Ukrainian.

Written in Rust on top of [GPUI Kit](https://gpui-kit.com).

Used by:

- [Quest Sideloader](https://github.com/JonnyBro/quest-sideloader-rust) starting from v3.0.0
- [OnlineFix Launcher](https://github.com/JonnyBro/online-fix-launcher) starting from v2.0.0
- [Prybar](https://github.com/JonnyBro/prybar) starting from v3.0.0
- [The Sims 4 Mod Manager](https://github.com/JonnyBro/sims4-mod-manager) starting from v1.0.0

## Features

- Switch between light and dark color schemes with the app's own accent, the
  Geist font and an interface scale (`theme`).
- Build the window from a sidebar, page panels and a status bar (`shell`).
- Put together page titles, toolbars and form fields (`page`).
- Draw framed tables, from simple rows to a full `DataTable` (`table`).
- Show states with badges and dots (`badge`).
- Lay out the settings page, with the look and language section ready to use
  (`settings`, `appearance`).

## Gallery

`examples/gallery.rs` shows every widget in a small working window.

1. Clone the repository -
   `git clone https://github.com/JonnyBro/jonny-rust-ui.git`.
1. Run the gallery - `cargo run --example gallery -- red en`.

The accents are `blue`, `red`, `orange` and `green`, the languages are `en`,
`ru` and `uk`. You'll need Rust 1.95+, clang, mold and the dev packages for
fontconfig, freetype, Wayland, xkbcommon, xcb and Vulkan.

## Adding it to an app

1. Add the dependency:

   ```toml
   jonny-rust-ui = { git = "https://github.com/JonnyBro/jonny-rust-ui", tag = "v0.1.7" }
   ```

1. Call `install` once, right after `gpui_kit::init`:

   ```rust
   theme::install(Brand { name: "Quest", accent: Accent::BLUE }, cx);
   ```

1. Call `theme::apply` when the window opens and when the settings change.
1. Build the window from `shell::sidebar`, `shell::body` and
   `shell::status_bar`. For two pages side by side wrap each in `shell::pane`.
1. Build the settings from `settings::SettingsPage`. `Section::look` comes first
   and `Section::app` last.

Notes:

- The window root needs `cx.theme().sidebar` as its background, the page panel
  lies on top of it.
- For dropped files put `shell::drop_highlight` last in the root. A background on
  the root itself stays hidden under the page.
- Set the language with `rust_i18n::set_locale`, the crate follows it. Keep
  `rust-i18n` on the same major version as here.
- Disabled tabs look the same as the rest, add `.opacity(0.5)` to them.
- `IconName::Delete` is a backspace key. For a trash can add `Trash` to your
  `icon_assets!`.
- The app and this crate need the same `gpui-kit` version, or the types won't
  match.
- `Brand::name` ends up in the scheme names ("Quest Dark"), and the apps save
  those in their settings. Don't change it later.
- To try local changes in an app, add this to the app's `Cargo.toml`, but don't
  commit it:

  ```toml
  [patch."https://github.com/JonnyBro/jonny-rust-ui"]
  jonny-rust-ui = { path = "../jonny-rust-ui" }
  ```

## License

GPL-3.0-or-later. [Geist](https://github.com/vercel/geist-font) in `assets/fonts`
is under the OFL.
