# jonny-rust-ui

The shared look of my [gpui](https://gpui.rs) apps: color schemes, fonts, the
window frame and the widgets they have in common. It's built on
[GPUI Kit](https://gpui-kit.com) and styled after
[shadcn/ui](https://ui.shadcn.com).

Used by:

- [Quest Sideloader](https://github.com/JonnyBro/quest-sideloader-rust) - soon
- [OnlineFix Launcher](https://github.com/JonnyBro/online-fix-launcher) - soon
- [Prybar](https://github.com/JonnyBro/prybar) - soon
- [The Sims 4 Mod Manager](https://github.com/JonnyBro/sims4-mod-manager) - soon

## Gallery

To see everything without any app, run `cargo run --example gallery -- red ru`.
The accents are `blue`, `red`, `orange` and `green`, the languages are `en`,
`ru` and `uk`.

On Linux you'll need clang, mold and the gpui libraries: fontconfig, freetype,
wayland, xkbcommon, xcb and Vulkan headers.

## Adding it to an app

1. Add the dependency:

   ```toml
   jonny-rust-ui = { git = "https://github.com/JonnyBro/jonny-rust-ui", tag = "v0.1.6" }
   ```

1. Call `install` once, right after `gpui_kit::init`:

   ```rust
   theme::install(Brand { name: "Quest", accent: Accent::BLUE }, cx);
   ```

1. Call `theme::apply` when the window opens and when the settings change.
1. Build the window from `shell::body`, `shell::sidebar` and
   `shell::status_bar`. `examples/gallery.rs` is a small working window, copy
   from there.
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
