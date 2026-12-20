//! The look of tables: hand-made ones and `DataTable`.

use gpui_kit::component::table::{DataTable, TableDelegate, TableState};
use gpui_kit::component::{ActiveTheme, Sizable, Size, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::shell::{corners, page_width};
use crate::theme::scale;

const HEAD_REMS: f32 = 2.25;

/// A whole table: as tall as its rows, but no taller than the page, so `body`
/// has to scroll. Put it into a column.
pub fn framed_table(
	head: impl IntoElement,
	body: impl IntoElement,
	rows: usize,
	row_height: impl Into<Pixels>,
	cx: &App,
) -> Div {
	let theme = cx.theme();
	// The theme's font size is the rem.
	let head_height = theme.font_size * HEAD_REMS;
	let borders = px(2.);
	v_flex()
		.relative()
		.min_h_0()
		.mx_5()
		.mb_4()
		.h(head_height + row_height.into() * rows as f32 + borders)
		.child(table_frame(cx).m_0().size_full().child(head).child(body))
		.child(corners(theme.radius, theme.background))
}

/// A `DataTable` in the same frame. Fills the rest of the column it's in.
/// `row_height` is for the 100% scale.
pub fn framed_data_table<D: TableDelegate>(
	state: &Entity<TableState<D>>,
	row_height: f32,
	cx: &App,
) -> Div {
	let theme = cx.theme();
	let table = DataTable::new(state)
		.bordered(false)
		.with_size(Size::Size(px(row_height * scale(cx))))
		.header_row_height(theme.font_size * HEAD_REMS);
	v_flex()
		.relative()
		.flex_1()
		.min_w_0()
		.min_h_0()
		.mx_5()
		.mb_4()
		.text_sm()
		.child(table_frame(cx).m_0().flex_1().child(table))
		.child(corners(theme.radius, theme.background))
}

/// The room for columns in a row, with `beside` taken by something next to the
/// table.
pub fn table_width(window: &Window, beside: impl Into<Pixels>, cx: &App) -> Pixels {
	// The frame's margins and the row's paddings.
	let space = window.rem_size() * (2.5 + 2.);
	let borders = px(2.);
	page_width(window, cx) - beside.into() - space - borders
}

/// Only the border, for tables that `framed_table` doesn't fit.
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
		.h(rems(HEAD_REMS))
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
