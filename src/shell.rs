use gpui_kit::assets::IconName;
use gpui_kit::component::sidebar::SidebarHeader;
use gpui_kit::component::{ActiveTheme, Icon, Sizable, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::badge::{Tone, dot};
use crate::theme::scale;

/// Grows with the interface scale, so labels keep fitting.
pub fn sidebar_width(cx: &App) -> Pixels {
	px(228. * scale(cx))
}

/// The window under the title bar: the sidebar and the page in a rounded panel.
/// Add a logs panel and `status_bar` below it.
pub fn body(sidebar: impl IntoElement, page: impl IntoElement, cx: &App) -> Div {
	h_flex()
		.flex_1()
		.min_h_0()
		.w_full()
		.items_stretch()
		.child(sidebar)
		.child(div().flex_1().min_w_0().pt_2().pr_2().child(pane(page, cx)))
}

/// The rounded panel `body` puts the page in, for windows built another way. It
/// fills its parent; the window background has to be around it.
pub fn pane(content: impl IntoElement, cx: &App) -> Div {
	let theme = cx.theme();
	div()
		.relative()
		.size_full()
		.child(panel(cx).size_full().child(content))
		.child(corners(theme.radius_lg, theme.sidebar))
}

/// The width `body` leaves for the page. gpui knows sizes only after layout, so
/// views that hide table columns go by this.
pub fn page_width(window: &Window, cx: &App) -> Pixels {
	let margin = window.rem_size() * 0.5;
	let borders = px(2.);
	window.viewport_size().width - sidebar_width(cx) - margin - borders
}

/// A rounded surface on the window background.
pub fn panel(cx: &App) -> Div {
	let theme = cx.theme();
	div()
		.rounded(theme.radius_lg)
		.border_1()
		.border_color(theme.border)
		.bg(theme.background)
		.overflow_hidden()
}

/// gpui clips to a rectangle, so content would poke out of rounded corners. This
/// ring in the color around the surface covers them; put it over the surface.
pub(crate) fn corners(radius: Pixels, ground: Hsla) -> Div {
	// Just past what a square corner sticks out: radius * (sqrt(2) - 1).
	let width = radius * 0.5;
	div()
		.absolute()
		.inset(-width)
		.rounded(radius + width)
		.border(width)
		.border_color(ground)
}

/// Lights up the window while files are dragged over it. The last child of the
/// root, which must be `relative`; the root also handles the drop.
pub fn drop_highlight(cx: &App) -> Div {
	let color = cx.theme().primary;
	div()
		.absolute()
		.inset_0()
		.drag_over::<ExternalPaths>(move |style, _, _, _| {
			style.bg(color.opacity(0.08)).border_2().border_color(color)
		})
}

/// `header` is usually a `switcher`, `footer` the settings item.
pub fn sidebar(
	header: impl IntoElement,
	groups: impl IntoIterator<Item = Div>,
	footer: impl IntoElement,
	cx: &App,
) -> Div {
	v_flex()
		.w(sidebar_width(cx))
		.flex_shrink_0()
		.p_2()
		.gap_2()
		.text_color(cx.theme().sidebar_foreground)
		.child(header)
		.child(
			v_flex()
				.id("sidebar-groups")
				.flex_1()
				.min_h_0()
				.gap_2()
				.overflow_y_scroll()
				.children(groups),
		)
		.child(footer)
}

pub fn nav_group(
	title: impl Into<SharedString>,
	items: impl IntoIterator<Item = AnyElement>,
	cx: &App,
) -> Div {
	group(title.into(), None, items, cx)
}

/// `action` sits at the end of the title row, for example a fold button.
pub fn nav_group_with(
	title: impl Into<SharedString>,
	action: impl IntoElement,
	items: impl IntoIterator<Item = AnyElement>,
	cx: &App,
) -> Div {
	group(title.into(), Some(action.into_any_element()), items, cx)
}

fn group(
	title: SharedString,
	action: Option<AnyElement>,
	items: impl IntoIterator<Item = AnyElement>,
	cx: &App,
) -> Div {
	v_flex()
		.gap_0p5()
		.child(
			h_flex()
				.h(rems(1.75))
				.pl_2p5()
				.pr_1()
				.text_xs()
				.font_medium()
				.text_color(cx.theme().muted_foreground)
				.child(div().flex_1().min_w_0().truncate().child(title))
				.children(action),
		)
		.children(items)
}

/// Add `on_click`, and a count or a badge as a child.
pub fn nav_item(
	id: impl Into<ElementId>,
	icon: impl Into<Icon>,
	label: impl Into<SharedString>,
	active: bool,
	cx: &App,
) -> Stateful<Div> {
	let theme = cx.theme();
	let icon = icon.into().size_4().text_color(if active {
		theme.link
	} else {
		theme.muted_foreground
	});
	h_flex()
		.id(id)
		.w_full()
		.flex_shrink_0()
		.h(rems(2.25))
		.px_2p5()
		.gap_2p5()
		.rounded(theme.radius)
		.cursor_pointer()
		// No bolder text here: it's wider, so the label would jump on a click.
		.when(active, |item| item.bg(theme.sidebar_accent))
		.hover(|item| item.bg(theme.sidebar_accent))
		.child(icon)
		.child(div().flex_1().min_w_0().truncate().child(label.into()))
}

/// The app icon. `state` puts a connection dot on its corner.
pub fn app_icon(image: impl Into<ImageSource>, state: Option<Tone>, cx: &App) -> Div {
	let ground = cx.theme().sidebar;
	div()
		.relative()
		.flex_shrink_0()
		.size_8()
		.child(img(image).size_full())
		.children(state.map(|tone| {
			div()
				.absolute()
				.right(px(-4.))
				.bottom(px(-4.))
				.p(px(2.))
				.rounded_full()
				.bg(ground)
				.child(dot(tone, cx))
		}))
}

/// The top left corner: the app icon and what the user works with. With `menu`
/// it shows a chevron; attach the menu itself with `dropdown_menu`.
pub fn switcher(
	icon: impl IntoElement,
	title: impl Into<SharedString>,
	subtitle: impl Into<SharedString>,
	menu: bool,
	cx: &App,
) -> SidebarHeader {
	let muted = cx.theme().muted_foreground;
	SidebarHeader::new().w_full().child(
		h_flex()
			.w_full()
			.gap_2p5()
			.child(icon)
			.child(
				v_flex()
					.flex_1()
					.min_w_0()
					.child(div().truncate().font_semibold().child(title.into()))
					.child(
						div()
							.truncate()
							.text_xs()
							.text_color(muted)
							.child(subtitle.into()),
					),
			)
			.when(menu, |row| {
				row.child(
					Icon::new(IconName::ChevronsUpDown)
						.small()
						.text_color(muted),
				)
			}),
	)
}

/// Add `status_item`s as children, then a `flex_1` spacer, then the right side.
pub fn status_bar(cx: &App) -> Div {
	h_flex()
		.w_full()
		.flex_shrink_0()
		.h(rems(2.25))
		.px_4()
		.gap_5()
		.overflow_hidden()
		.text_sm()
		.text_color(cx.theme().sidebar_foreground)
}

pub fn status_item(icon: Option<Icon>, text: impl Into<SharedString>) -> Div {
	h_flex()
		.flex_shrink_0()
		.gap_1p5()
		.children(icon.map(|icon| icon.small()))
		.child(text.into())
}
