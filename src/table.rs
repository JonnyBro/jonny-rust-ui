//! The look of hand-made tables. `DataTable` gets the same border from the theme.

use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::*;

/// Holds `table_head` and then the rows, or a list of them with `flex_1`.
pub fn table_frame(cx: &App) -> Div {
	let theme = cx.theme();
	v_flex()
		.min_h_0()
		.mx_5()
		.mb_4()
		.rounded(theme.radius)
		.border_1()
		.border_color(theme.border)
		.bg(theme.table)
		.overflow_hidden()
}

pub fn table_head(cx: &App) -> Div {
	let theme = cx.theme();
	h_flex()
		.w_full()
		.flex_shrink_0()
		.h(rems(2.25))
		.px_4()
		.gap_4()
		// The frame clips to a rectangle, so its corners need rounding here too.
		.rounded_t(theme.radius)
		.bg(theme.table_head)
		.text_sm()
		.font_medium()
		.text_color(theme.table_head_foreground)
}

pub fn table_row(
	id: impl Into<ElementId>,
	height: impl Into<Length> + Clone,
	selected: bool,
	cx: &App,
) -> Stateful<Div> {
	let theme = cx.theme();
	let hover = theme.list_hover;
	h_flex()
		.id(id)
		.w_full()
		.flex_shrink_0()
		.h(height)
		.px_4()
		.gap_4()
		// On top, so the last row doesn't double the frame's border.
		.border_t_1()
		.border_color(theme.table_row_border)
		.map(|row| match selected {
			true => row.bg(theme.list_active),
			false => row.hover(move |row| row.bg(hover)),
		})
}
