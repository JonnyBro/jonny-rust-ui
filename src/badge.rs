use gpui_kit::component::{ActiveTheme, StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::*;

/// What a status means; the theme decides how it looks.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
	Success,
	Warning,
	Danger,
	/// News worth a look, such as an available update.
	Accent,
	/// Something in progress.
	Neutral,
	/// Nothing to do here. The text is dimmed too.
	Muted,
}

impl Tone {
	pub fn color(self, cx: &App) -> Hsla {
		let theme = cx.theme();
		match self {
			Self::Success => theme.success,
			Self::Warning => theme.warning,
			Self::Danger => theme.danger,
			Self::Accent => theme.link,
			Self::Neutral => theme.foreground,
			Self::Muted => theme.muted_foreground,
		}
	}
}

pub fn dot(tone: Tone, cx: &App) -> Div {
	div()
		.size_2()
		.flex_shrink_0()
		.rounded_full()
		.bg(tone.color(cx))
}

/// A pill with a colored dot and plain text.
#[derive(IntoElement)]
pub struct Badge {
	tone: Tone,
	text: SharedString,
	hollow: bool,
}

impl Badge {
	pub fn new(tone: Tone, text: impl Into<SharedString>) -> Self {
		Self {
			tone,
			text: text.into(),
			hollow: false,
		}
	}

	/// A ring instead of a dot, for "not yet" and "nothing new".
	pub fn hollow(mut self) -> Self {
		self.hollow = true;
		self
	}
}

impl RenderOnce for Badge {
	fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
		let theme = cx.theme();
		let mark = dot(self.tone, cx).when(self.hollow, |dot| {
			dot.bg(theme.transparent)
				.border_2()
				.border_color(self.tone.color(cx))
		});
		let pill = h_flex()
			.flex_shrink_0()
			.gap_1p5()
			.px_2()
			.py_0p5()
			.rounded_full()
			.border_1()
			.border_color(theme.input)
			.text_xs()
			.font_medium()
			.whitespace_nowrap()
			.text_color(match self.tone {
				Tone::Muted => theme.muted_foreground,
				_ => theme.foreground,
			})
			.child(mark)
			.child(self.text);
		// A block parent would stretch the pill, so a row holds it.
		h_flex().child(pill)
	}
}
