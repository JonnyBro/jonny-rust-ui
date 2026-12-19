//! The settings page: sections on the left, rows of settings on the right.

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::{ActiveTheme, Icon, Sizable, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::*;
use rust_i18n::t;

use crate::page::PageHeader;
use crate::shell::nav_item;

/// A section in the list. Start with `look`, end with `app`.
pub struct Section {
	icon: Icon,
	label: SharedString,
}

impl Section {
	pub fn new(icon: impl Into<Icon>, label: impl Into<SharedString>) -> Self {
		Self {
			icon: icon.into(),
			label: label.into(),
		}
	}

	/// "Appearance and language", with `AppearanceSettings` inside.
	pub fn look() -> Self {
		Self::new(
			Icon::new(IconName::Palette),
			t!("settings.look").into_owned(),
		)
	}

	/// What is about the app itself: updates, notifications, the menu entry.
	pub fn app() -> Self {
		Self::new(
			Icon::new(IconName::Settings2),
			t!("settings.app").into_owned(),
		)
	}
}

type OnSelect = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct SettingsPage {
	sections: Vec<Section>,
	active: usize,
	content: AnyElement,
	footer: Option<AnyElement>,
	on_select: OnSelect,
}

impl SettingsPage {
	/// `content` holds the settings of the `active` section.
	pub fn new(
		sections: impl IntoIterator<Item = Section>,
		active: usize,
		content: impl IntoElement,
		on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
	) -> Self {
		Self {
			sections: sections.into_iter().collect(),
			active,
			content: content.into_any_element(),
			footer: None,
			on_select: Rc::new(on_select),
		}
	}

	/// Stays at the bottom, for "Save" and "Revert" while something is unsaved.
	pub fn footer(mut self, footer: impl IntoElement) -> Self {
		self.footer = Some(footer.into_any_element());
		self
	}
}

impl RenderOnce for SettingsPage {
	fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
		let sections: Vec<_> = self
			.sections
			.into_iter()
			.enumerate()
			.map(|(ix, section)| {
				let on_select = self.on_select.clone();
				nav_item(
					("settings-section", ix),
					section.icon,
					section.label,
					ix == self.active,
					cx,
				)
				.on_click(move |_, window, cx| on_select(ix, window, cx))
			})
			.collect();
		let border = cx.theme().border;
		v_flex()
			.size_full()
			.child(PageHeader::new(t!("settings.title").into_owned()))
			.child(
				h_flex()
					.flex_1()
					.min_h_0()
					.items_stretch()
					.child(
						v_flex()
							.w(rems(13.))
							.flex_shrink_0()
							.px_2p5()
							.gap_0p5()
							.children(sections),
					)
					.child(
						div()
							// The section is in the id, so a new one starts at the top.
							.id(("settings-content", self.active))
							.flex_1()
							.min_w_0()
							.overflow_y_scroll()
							.child(
								v_flex()
									.max_w(rems(56.))
									.pl_4()
									.pr_5()
									.pb_5()
									.gap_6()
									.child(self.content),
							),
					),
			)
			.children(self.footer.map(|footer| {
				h_flex()
					.flex_shrink_0()
					.gap_2()
					.px_5()
					.py_3()
					.border_t_1()
					.border_color(border)
					.child(footer)
			}))
	}
}

/// A row: the label on the left, the control with a hint under it on the right.
#[derive(IntoElement)]
pub struct Setting {
	label: SharedString,
	control: AnyElement,
	hint: Option<SharedString>,
}

impl Setting {
	pub fn new(label: impl Into<SharedString>, control: impl IntoElement) -> Self {
		Self {
			label: label.into(),
			control: control.into_any_element(),
			hint: None,
		}
	}

	pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
		self.hint = Some(hint.into());
		self
	}
}

impl RenderOnce for Setting {
	fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
		let muted = cx.theme().muted_foreground;
		h_flex()
			.w_full()
			.items_start()
			.gap_4()
			.child(
				div()
					.w(rems(12.))
					.flex_shrink_0()
					.pt_0p5()
					.text_color(muted)
					.child(self.label),
			)
			.child(
				v_flex()
					.flex_1()
					.min_w_0()
					.gap_1p5()
					.child(self.control)
					.children(
						self.hint
							.map(|hint| div().text_sm().text_color(muted).child(hint)),
					),
			)
	}
}

/// Settings of one section, with a title when the section has several groups.
pub fn setting_group(
	title: Option<SharedString>,
	settings: impl IntoIterator<Item = AnyElement>,
) -> Div {
	v_flex()
		.w_full()
		.gap_4()
		.children(title.map(|title| div().font_semibold().child(title)))
		.children(settings)
}

/// A choice out of a few options; `on_select` gets the index.
pub fn segments(
	id: impl Into<ElementId>,
	labels: impl IntoIterator<Item = impl Into<SharedString>>,
	selected: usize,
	on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Div {
	// A column would stretch the bar, so a row holds it.
	h_flex().child(
		TabBar::new(id)
			.segmented()
			.small()
			.min_w_0()
			.selected_index(selected)
			.on_click(move |ix: &usize, window, cx| on_select(*ix, window, cx))
			.children(labels.into_iter().map(|label| Tab::new().label(label))),
	)
}
