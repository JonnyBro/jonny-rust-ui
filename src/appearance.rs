use std::rc::Rc;

use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, Disableable, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::*;
use rust_i18n::t;

use crate::settings::{Setting, segments, setting_group};
use crate::theme::{self, Appearance, Mode, SCALE_MAX, SCALE_MIN, Scheme};

type OnChange = Rc<dyn Fn(&Appearance, &mut Window, &mut App)>;
type OnLanguage = Rc<dyn Fn(Option<&'static str>, &mut Window, &mut App)>;

struct Languages {
	current: Option<&'static str>,
	choices: &'static [(&'static str, &'static str)],
	on_change: OnLanguage,
}

impl Languages {
	fn tabs(&self) -> Div {
		let choices = self.choices;
		let names = choices.iter().map(|(_, name)| (*name).to_owned());
		// The system language goes first.
		let labels = std::iter::once(t!("appearance.language_system").into_owned()).chain(names);
		let selected = self
			.current
			.and_then(|code| choices.iter().position(|(c, _)| *c == code))
			.map_or(0, |ix| ix + 1);
		let on_change = self.on_change.clone();
		segments("language", labels, selected, move |ix, window, cx| {
			let code = ix.checked_sub(1).map(|ix| choices[ix].0);
			on_change(code, window, cx);
		})
	}
}

/// The theme, scheme and scale settings. A choice applies at once; `on_change`
/// only has to save it. The scale is read back with `theme::scale`.
#[derive(IntoElement)]
pub struct AppearanceSettings {
	current: Appearance,
	on_change: OnChange,
	languages: Option<Languages>,
}

impl AppearanceSettings {
	pub fn new(
		current: Appearance,
		on_change: impl Fn(&Appearance, &mut Window, &mut App) + 'static,
	) -> Self {
		Self {
			current,
			on_change: Rc::new(on_change),
			languages: None,
		}
	}

	/// `choices` are locale codes with names in their own language, `None` is the
	/// system language. The app sets the locale itself.
	pub fn languages(
		mut self,
		current: Option<&'static str>,
		choices: &'static [(&'static str, &'static str)],
		on_change: impl Fn(Option<&'static str>, &mut Window, &mut App) + 'static,
	) -> Self {
		self.languages = Some(Languages {
			current,
			choices,
			on_change: Rc::new(on_change),
		});
		self
	}

	fn choose(
		&self,
		change: impl Fn(&mut Appearance) + 'static,
	) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
		let mut next = self.current.clone();
		change(&mut next);
		let on_change = self.on_change.clone();
		move |_, window, cx| {
			theme::apply(&next, window, cx);
			on_change(&next, window, cx);
		}
	}

	fn modes(&self) -> Div {
		const MODES: [Mode; 3] = [Mode::System, Mode::Dark, Mode::Light];
		let labels = MODES.map(|mode| {
			match mode {
				Mode::System => t!("appearance.system"),
				Mode::Dark => t!("appearance.dark"),
				Mode::Light => t!("appearance.light"),
			}
			.into_owned()
		});
		let selected = MODES
			.iter()
			.position(|mode| *mode == self.current.mode)
			.unwrap_or(0);
		let current = self.current.clone();
		let on_change = self.on_change.clone();
		segments("theme-mode", labels, selected, move |ix, window, cx| {
			let next = Appearance {
				mode: MODES[ix],
				..current.clone()
			};
			theme::apply(&next, window, cx);
			on_change(&next, window, cx);
		})
	}

	fn schemes(&self, dark: bool, cx: &App) -> Div {
		let own = theme::default_scheme(dark, cx);
		let schemes = || theme::schemes(cx).iter().filter(|s| s.dark == dark);
		let saved = match dark {
			true => &self.current.dark_scheme,
			false => &self.current.light_scheme,
		};
		// `apply` falls back to the app's own scheme the same way.
		let chosen = match schemes().any(|s| s.name == *saved) {
			true => saved,
			false => &own,
		};
		let in_use = match self.current.mode {
			Mode::System => true,
			Mode::Dark => dark,
			Mode::Light => !dark,
		};
		let cards = schemes().enumerate().map(|(ix, scheme)| {
			let name = scheme.name.clone();
			let label = match name == own {
				true => t!("appearance.default").into_owned(),
				false => name.clone(),
			};
			let selected = name == *chosen;
			scheme_card(scheme, label, selected, in_use, cx)
				.id((if dark { "dark-scheme" } else { "light-scheme" }, ix))
				// Picking a scheme also picks its mode.
				.on_click(self.choose(move |a| {
					if dark {
						a.dark_scheme = name.clone();
						a.mode = Mode::Dark;
					} else {
						a.light_scheme = name.clone();
						a.mode = Mode::Light;
					}
				}))
		});
		h_flex().flex_wrap().gap_2().children(cards)
	}
}

/// A tiny window in the scheme's colors. The choice of the mode that isn't in
/// use is shown fainter.
fn scheme_card(scheme: &Scheme, label: String, selected: bool, in_use: bool, cx: &App) -> Div {
	let theme = cx.theme();
	let hover = theme.list_hover;
	let line = |width: f32| {
		div()
			.h(px(4.))
			.w(px(width))
			.rounded_full()
			.bg(scheme.foreground.opacity(0.6))
	};
	let preview = h_flex()
		.h(px(64.))
		.p(px(4.))
		.rounded(theme.radius)
		.border_1()
		.border_color(theme.border)
		.bg(scheme.surface)
		.child(div().w(px(30.)))
		.child(
			v_flex()
				.flex_1()
				.h_full()
				.p_2()
				.gap_1p5()
				.rounded(px(5.))
				.bg(scheme.background)
				.child(line(64.))
				.child(line(44.))
				.child(
					div()
						.mt_1()
						.h(px(12.))
						.w(px(38.))
						.rounded(px(4.))
						.bg(scheme.accent),
				),
		);
	v_flex()
		.w(px(150.))
		.gap_1()
		.p_1()
		.rounded(theme.radius_lg)
		.border_2()
		.border_color(match (selected, in_use) {
			(true, true) => theme.primary,
			(true, false) => theme.muted_foreground.opacity(0.4),
			_ => theme.transparent,
		})
		.cursor_pointer()
		.hover(move |card| card.bg(hover))
		.child(preview)
		.child(div().px_1().text_sm().truncate().child(label))
}

fn scale_control(cx: &App) -> Div {
	let scale = theme::scale(cx);
	let step = |id: &'static str, label: &'static str, by: f32, enabled: bool| {
		Button::new(id)
			.label(label)
			.small()
			.outline()
			.disabled(!enabled)
			.on_click(move |_, _, cx| theme::set_scale(theme::scale(cx) + by, cx))
	};
	h_flex()
		.gap_2()
		.child(step("scale-down", "-", -0.1, scale > SCALE_MIN))
		.child(
			div()
				.w(rems(3.5))
				.text_center()
				.child(format!("{:.0}%", scale * 100.)),
		)
		.child(step("scale-up", "+", 0.1, scale < SCALE_MAX))
		.child(
			Button::new("scale-reset")
				.label(t!("appearance.reset").into_owned())
				.small()
				.outline()
				.disabled((scale - 1.).abs() < f32::EPSILON)
				.on_click(|_, _, cx| theme::set_scale(1., cx)),
		)
}

impl RenderOnce for AppearanceSettings {
	fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
		let row = |key: &str, control: Div| {
			Setting::new(t!(key).into_owned(), control).into_any_element()
		};
		let language = self
			.languages
			.as_ref()
			.map(|languages| row("appearance.language", languages.tabs()));
		let rows = [
			row("appearance.scale", scale_control(cx)),
			row("appearance.theme", self.modes()),
			row("appearance.dark_scheme", self.schemes(true, cx)),
			row("appearance.light_scheme", self.schemes(false, cx)),
		];
		setting_group(None, language.into_iter().chain(rows))
	}
}
