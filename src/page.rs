use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, Icon, Sizable, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::*;

/// The title of a page, with the main actions on the right.
#[derive(IntoElement)]
pub struct PageHeader {
	title: SharedString,
	count: Option<SharedString>,
	subtitle: Option<SharedString>,
	subtitle_tooltip: Option<SharedString>,
	refresh: Option<Button>,
	refreshing: bool,
	actions: Vec<AnyElement>,
}

impl PageHeader {
	pub fn new(title: impl Into<SharedString>) -> Self {
		Self {
			title: title.into(),
			count: None,
			subtitle: None,
			subtitle_tooltip: None,
			refresh: None,
			refreshing: false,
			actions: Vec::new(),
		}
	}

	pub fn count(mut self, count: usize) -> Self {
		self.count = Some(count.to_string().into());
		self
	}

	pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
		self.subtitle = Some(subtitle.into());
		self
	}

	/// Details for the subtitle, can have several lines.
	pub fn subtitle_tooltip(mut self, text: impl Into<SharedString>) -> Self {
		self.subtitle_tooltip = Some(text.into());
		self
	}

	/// Sits next to the title, since that's what it refreshes.
	pub fn refresh(
		mut self,
		tooltip: impl Into<SharedString>,
		on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
	) -> Self {
		self.refresh = Some(
			Button::new("page-refresh")
				.icon(Icon::new(IconName::RefreshCw))
				.ghost()
				.small()
				.tooltip(tooltip.into())
				.on_click(on_click),
		);
		self
	}

	/// Spins the refresh button.
	pub fn refreshing(mut self, refreshing: bool) -> Self {
		self.refreshing = refreshing;
		self
	}

	pub fn action(mut self, action: impl IntoElement) -> Self {
		self.actions.push(action.into_any_element());
		self
	}
}

impl RenderOnce for PageHeader {
	fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
		let muted = cx.theme().muted_foreground;
		let title = h_flex()
			.gap_2()
			.min_w_0()
			.child(div().truncate().text_xl().font_semibold().child(self.title))
			.children(
				self.count
					.map(|count| div().text_xl().text_color(muted).child(count)),
			)
			.children(self.refresh.map(|button| button.loading(self.refreshing)));
		let tooltip = self.subtitle_tooltip;
		let subtitle = self.subtitle.map(|subtitle| {
			div()
				.id("page-subtitle")
				// Only as wide as the text, so the tooltip doesn't show beside it.
				.self_start()
				.max_w_full()
				.truncate()
				.text_sm()
				.text_color(muted)
				.child(subtitle)
				.when_some(tooltip, |subtitle, text| {
					subtitle.tooltip(move |window, cx| Tooltip::new(text.clone()).build(window, cx))
				})
		});
		h_flex()
			.w_full()
			.flex_shrink_0()
			.flex_wrap()
			.gap_2()
			.px_5()
			.pt_4()
			.pb_3()
			.child(
				v_flex()
					.flex_1()
					.min_w(rems(14.))
					.child(title)
					.children(subtitle),
			)
			.children(self.actions)
	}
}

/// A row of filters and buttons under the header.
pub fn toolbar() -> Div {
	h_flex()
		.w_full()
		.flex_shrink_0()
		.flex_wrap()
		.gap_2()
		.px_5()
		.pb_3()
}

/// A labeled setting.
pub fn field(label: impl Into<SharedString>, control: impl IntoElement, cx: &App) -> Div {
	v_flex()
		.gap_2()
		.child(
			div()
				.text_sm()
				.font_medium()
				.text_color(cx.theme().muted_foreground)
				.child(label.into()),
		)
		.child(control)
}
