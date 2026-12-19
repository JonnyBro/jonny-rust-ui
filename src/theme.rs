use std::borrow::Cow;

use gpui_kit::component::scroll::ScrollbarMode;
use gpui_kit::component::{ActiveTheme, Theme, ThemeMode, ThemeRegistry};
use gpui_kit::*;

/// The app's own two schemes hold `$` placeholders that `Brand` fills in.
const THEMES: &str = include_str!("../assets/themes.json");

/// What makes one app differ from another.
#[derive(Clone, Copy)]
pub struct Brand {
	/// Names the app's own schemes: "Quest" gives "Quest Dark" and "Quest Light".
	pub name: &'static str,
	pub accent: Accent,
}

/// Hex colors of the app's own schemes. The other schemes keep their accents.
#[derive(Clone, Copy)]
pub struct Accent {
	pub primary: &'static str,
	pub hover: &'static str,
	pub active: &'static str,
	pub on_primary: &'static str,
	/// Links, focus rings and active icons.
	pub dark_text: &'static str,
	pub light_text: &'static str,
	/// The background of a selected row.
	pub dark_row: &'static str,
	pub light_row: &'static str,
}

impl Accent {
	pub const BLUE: Self = Self {
		primary: "#2563eb",
		hover: "#1d4ed8",
		active: "#1e40af",
		on_primary: "#ffffff",
		dark_text: "#60a5fa",
		light_text: "#1d4ed8",
		dark_row: "#14203a",
		light_row: "#dbeafe",
	};
	pub const RED: Self = Self {
		primary: "#dc2626",
		hover: "#b91c1c",
		active: "#991b1b",
		on_primary: "#ffffff",
		dark_text: "#f87171",
		light_text: "#b91c1c",
		dark_row: "#2c1414",
		light_row: "#fee2e2",
	};
	pub const ORANGE: Self = Self {
		primary: "#f97316",
		hover: "#fb8a3c",
		active: "#ea670c",
		on_primary: "#1c0a02",
		dark_text: "#fb923c",
		light_text: "#c2410c",
		dark_row: "#26180d",
		light_row: "#ffedd5",
	};
	pub const GREEN: Self = Self {
		primary: "#22c55e",
		hover: "#4ade80",
		active: "#16a34a",
		on_primary: "#052e12",
		dark_text: "#4ade80",
		light_text: "#15803d",
		dark_row: "#12261a",
		light_row: "#dcfce7",
	};
}

impl Brand {
	fn dark(&self) -> String {
		format!("{} Dark", self.name)
	}

	fn light(&self) -> String {
		format!("{} Light", self.name)
	}

	fn themes(&self) -> String {
		let a = &self.accent;
		[
			("$app", self.name),
			("$primary", a.primary),
			("$hover", a.hover),
			("$active", a.active),
			("$on_primary", a.on_primary),
			("$dark_text", a.dark_text),
			("$light_text", a.light_text),
			("$dark_row", a.dark_row),
			("$light_row", a.light_row),
		]
		.iter()
		.fold(THEMES.to_owned(), |text, (from, to)| text.replace(from, to))
	}
}

/// A color scheme as a scheme picker shows it.
pub struct Scheme {
	pub name: String,
	pub dark: bool,
	pub background: Hsla,
	pub surface: Hsla,
	pub foreground: Hsla,
	pub accent: Hsla,
}

struct Installed {
	brand: Brand,
	schemes: Vec<Scheme>,
}

impl Global for Installed {}

fn read_schemes(themes: &str) -> Vec<Scheme> {
	let file: serde_json::Value = serde_json::from_str(themes).unwrap_or_default();
	let color = |colors: &serde_json::Value, key: &str| {
		colors[key]
			.as_str()
			.and_then(|hex| u32::from_str_radix(hex.trim_start_matches('#'), 16).ok())
			.map(|value| Hsla::from(rgb(value)))
			.unwrap_or_default()
	};
	file["themes"]
		.as_array()
		.into_iter()
		.flatten()
		.map(|theme| {
			let colors = &theme["colors"];
			Scheme {
				name: theme["name"].as_str().unwrap_or_default().to_owned(),
				dark: theme["mode"] == "dark",
				background: color(colors, "background"),
				surface: color(colors, "sidebar.background"),
				foreground: color(colors, "foreground"),
				accent: color(colors, "primary.background"),
			}
		})
		.collect()
}

/// In the order of the themes file. Empty before `install`.
pub fn schemes(cx: &App) -> &[Scheme] {
	cx.try_global::<Installed>()
		.map_or(&[], |installed| &installed.schemes)
}

/// The app's own scheme, used when the settings name none.
pub fn default_scheme(dark: bool, cx: &App) -> String {
	cx.try_global::<Installed>()
		.map(|installed| match dark {
			true => installed.brand.dark(),
			false => installed.brand.light(),
		})
		.unwrap_or_default()
}

const UI_FONT: &str = "Geist";

/// Geist Mono is bundled; the rest only matter if loading it failed.
const MONO_FONTS: &[&str] = &[
	"Geist Mono",
	"JetBrains Mono",
	"DejaVu Sans Mono",
	"Cascadia Mono",
	"Consolas",
];

const FONTS_BUNDLED: [&[u8]; 8] = [
	include_bytes!("../assets/fonts/Geist-Regular.ttf"),
	include_bytes!("../assets/fonts/Geist-Medium.ttf"),
	include_bytes!("../assets/fonts/Geist-SemiBold.ttf"),
	include_bytes!("../assets/fonts/Geist-Bold.ttf"),
	include_bytes!("../assets/fonts/GeistMono-Regular.ttf"),
	include_bytes!("../assets/fonts/GeistMono-Medium.ttf"),
	include_bytes!("../assets/fonts/GeistMono-SemiBold.ttf"),
	include_bytes!("../assets/fonts/GeistMono-Bold.ttf"),
];

/// Call once, after `gpui_kit::init`.
pub fn install(brand: Brand, cx: &mut App) {
	let fonts = FONTS_BUNDLED.iter().map(|f| Cow::Borrowed(*f)).collect();
	if let Err(e) = cx.text_system().add_fonts(fonts) {
		tracing::error!("bundled fonts: {e}");
	}
	let themes = brand.themes();
	if let Err(e) = ThemeRegistry::global_mut(cx).load_themes_from_str(&themes) {
		tracing::error!("bundled themes: {e}");
	}
	cx.set_global(Installed {
		brand,
		schemes: read_schemes(&themes),
	});
	// Linux hides the bar until hover or scroll by default.
	Theme::set_scrollbar_mode(ScrollbarMode::Always, cx);
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Mode {
	#[default]
	System,
	Dark,
	Light,
}

/// The user's choice. An empty or unknown scheme name means the app's own one.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Appearance {
	pub mode: Mode,
	pub dark_scheme: String,
	pub light_scheme: String,
}

pub fn apply(appearance: &Appearance, window: &mut Window, cx: &mut App) {
	let pick = |name: &str, dark: bool| {
		let themes = ThemeRegistry::global(cx).themes();
		let own = default_scheme(dark, cx);
		themes
			.get(name)
			.or_else(|| themes.get(own.as_str()))
			.cloned()
	};
	let dark = pick(&appearance.dark_scheme, true);
	let light = pick(&appearance.light_scheme, false);
	let theme = Theme::global_mut(cx);
	if let Some(dark) = dark {
		theme.dark_theme = dark;
	}
	if let Some(light) = light {
		theme.light_theme = light;
	}
	match appearance.mode {
		Mode::System => Theme::sync_system_appearance(Some(window), cx),
		Mode::Dark => Theme::change(ThemeMode::Dark, Some(window), cx),
		Mode::Light => Theme::change(ThemeMode::Light, Some(window), cx),
	}
	// Changing the mode reloads the theme config, fonts included.
	apply_fonts(cx);
}

struct UiScale(f32);

impl Global for UiScale {}

pub const SCALE_MIN: f32 = 0.7;
pub const SCALE_MAX: f32 = 1.6;

pub fn scale(cx: &App) -> f32 {
	cx.try_global::<UiScale>().map_or(1., |s| s.0)
}

/// Rounds to tenths and keeps the scale usable. Before a window exists it
/// takes effect with the first `apply`.
pub fn set_scale(scale: f32, cx: &mut App) {
	let scale = ((scale * 10.).round() / 10.).clamp(SCALE_MIN, SCALE_MAX);
	cx.set_global(UiScale(scale));
	apply_fonts(cx);
	cx.refresh_windows();
}

/// gpui panics on text in a family it can't load, so only installed fonts are used.
fn apply_fonts(cx: &mut App) {
	let scale = scale(cx);
	let installed = cx.text_system().all_font_names();
	let ui = installed
		.iter()
		.any(|f| f == UI_FONT)
		.then(|| SharedString::from(UI_FONT));
	let mono = MONO_FONTS
		.iter()
		.find(|f| installed.iter().any(|i| i == *f))
		.map(|f| SharedString::from(*f));
	Theme::update(cx, |theme| {
		if let Some(ui) = ui {
			theme.font_family = ui;
		}
		if let Some(mono) = mono {
			theme.mono_font_family = mono;
		}
		// Sizes in the UI are rem-based, and the rem is this.
		theme.font_size = px(15. * scale);
		theme.mono_font_size = px(14. * scale);
	});
}

/// Package names, paths and logs.
pub trait Mono: Styled + Sized {
	fn mono(self, cx: &App) -> Self {
		self.font_family(cx.theme().mono_font_family.clone())
	}
}

impl<T: Styled> Mono for T {}

#[cfg(test)]
mod tests {
	use super::*;
	// gpui_kit's prelude has a `test` attribute of its own.
	use ::core::prelude::v1::test;
	use gpui_kit::component::ThemeSet;

	const BRAND: Brand = Brand {
		name: "Test",
		accent: Accent::BLUE,
	};

	#[test]
	fn brand_fills_every_placeholder() {
		let themes = BRAND.themes();
		assert!(!themes.contains('$'));
		let names: Vec<_> = read_schemes(&themes).into_iter().map(|s| s.name).collect();
		assert!(names.contains(&BRAND.dark()));
		assert!(names.contains(&BRAND.light()));
	}

	/// The editor gets light colors when a theme has no highlight block.
	#[test]
	fn themes_have_editor_colors() {
		let set: ThemeSet = serde_json::from_str(&BRAND.themes()).expect("themes.json parses");
		for theme in &set.themes {
			let highlight = theme.highlight.as_ref();
			assert!(
				highlight.is_some_and(|h| h.editor_background.is_some()),
				"{} has no editor colors",
				theme.name
			);
		}
	}

	/// gpui-component silently skips color names it doesn't know.
	#[test]
	fn themes_use_known_color_names() {
		let themes = BRAND.themes();
		let file: serde_json::Value = serde_json::from_str(&themes).expect("themes.json parses");
		let set: ThemeSet = serde_json::from_str(&themes).expect("themes.json parses");
		for (theme, raw) in set.themes.iter().zip(file["themes"].as_array().unwrap()) {
			let known = serde_json::to_value(&theme.colors).expect("colors serialize");
			for (key, value) in raw["colors"].as_object().unwrap() {
				assert_eq!(&known[key], value, "{}: {key}", theme.name);
			}
		}
	}
}
