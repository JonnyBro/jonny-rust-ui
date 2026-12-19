# jonny-rust-ui

The shared look of my [gpui](https://gpui.rs) apps: color schemes, fonts and
the interface scale. It's built on [GPUI Kit](https://gpui-kit.com) and styled
after [shadcn/ui](https://ui.shadcn.com).

Used by:

- [Quest Sideloader](https://github.com/JonnyBro/quest-sideloader-rust) - soon
- [OnlineFix Launcher](https://github.com/JonnyBro/online-fix-launcher) - soon
- [Prybar](https://github.com/JonnyBro/prybar) - soon
- [The Sims 4 Mod Manager](https://github.com/JonnyBro/sims4-mod-manager) - soon

## Gallery

To see the widgets without any app, run `cargo run --example gallery -- red`.
The accents are `blue`, `red`, `orange` and `green`.

On Linux you'll need clang, mold and the gpui libraries: fontconfig, freetype,
wayland, xkbcommon, xcb and Vulkan headers.

## Adding it to an app

1. Add the dependency:

   ```toml
   jonny-rust-ui = { git = "https://github.com/JonnyBro/jonny-rust-ui", tag = "v0.1.0" }
   ```

1. Call `install` once, right after `gpui_kit::init`:

   ```rust
   theme::install(Brand { name: "Quest", accent: Accent::BLUE }, cx);
   ```

1. Call `theme::apply` when the window opens and when the settings change.

Notes:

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
