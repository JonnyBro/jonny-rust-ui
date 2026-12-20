//! A window with everything in this crate, to check the look without any app.
//!
//! `cargo run --example gallery -- red ru`: the accent (blue, red, orange or
//! green), then the language (en, ru or uk).

use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::table::{Column, TableDelegate, TableState};
use gpui_kit::component::{ActiveTheme, Disableable, Icon, Sizable, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::*;
use jonny_rust_ui::appearance::AppearanceSettings;
use jonny_rust_ui::badge::{Badge, Tone, dot};
use jonny_rust_ui::page::{PageHeader, toolbar};
use jonny_rust_ui::settings::{Section, Setting, SettingsPage, setting_group};
use jonny_rust_ui::shell::{
	body, drop_highlight, nav_group, nav_group_with, nav_item, pane, sidebar, sidebar_width,
	status_bar, status_item, switcher,
};
use jonny_rust_ui::table::{framed_data_table, framed_table, table_head, table_row};
use jonny_rust_ui::theme::{self, Accent, Appearance, Brand, Mono};

#[derive(Clone, Copy, PartialEq)]
enum Page {
	Table,
	Panes,
	Controls,
	Settings,
}

struct Gallery {
	page: Page,
	section: usize,
	language: Option<&'static str>,
	appearance: Appearance,
	input: Entity<InputState>,
	files: Entity<TableState<Files>>,
	tab: usize,
	selected: usize,
	folded: bool,
	refreshing: bool,
	checked: bool,
	on: bool,
}

const LANGUAGES: &[(&str, &str)] = &[("en", "English"), ("ru", "Русский"), ("uk", "Українська")];

const ROW_HEIGHT: Pixels = px(41.);

const ROWS: [(&str, &str, &str, Tone, &str); 6] = [
	(
		"Beat Drop",
		"com.rhythm.beatdrop",
		"5.2 GB",
		Tone::Accent,
		"v3302",
	),
	(
		"Cloud Notes",
		"com.notes.cloud",
		"2.6 GB",
		Tone::Muted,
		"latest",
	),
	(
		"Desk Board",
		"com.office.deskboard",
		"248 MB",
		Tone::Success,
		"done",
	),
	(
		"Galaxy Tour",
		"com.space.galaxytour",
		"40 MB",
		Tone::Warning,
		"1 warning",
	),
	(
		"Mini Golf",
		"com.golf.minipark",
		"23 MB",
		Tone::Danger,
		"failed",
	),
	(
		"Puzzle Cube",
		"com.puzzle.cube",
		"12 MB",
		Tone::Neutral,
		"running",
	),
];

/// Enough rows and columns to scroll both ways.
struct Files;

impl TableDelegate for Files {
	fn columns_count(&self, _: &App) -> usize {
		4
	}

	fn rows_count(&self, _: &App) -> usize {
		50
	}

	fn column(&self, ix: usize, _: &App) -> Column {
		let name = ["Name", "Size", "Changed", "Path"][ix];
		Column::new(name, name).width(px(160.))
	}

	fn render_td(
		&mut self,
		row: usize,
		column: usize,
		_: &mut Window,
		_: &mut Context<TableState<Self>>,
	) -> impl IntoElement {
		match column {
			0 => format!("file_{row}.package"),
			1 => format!("{} KB", row * 37 + 5),
			2 => "2026-12-20".to_owned(),
			_ => format!("Mods/Build/file_{row}.package"),
		}
	}
}

impl Gallery {
	fn nav(
		&self,
		id: &'static str,
		icon: IconName,
		label: &'static str,
		page: Page,
		cx: &mut Context<Self>,
	) -> Stateful<Div> {
		nav_item(id, Icon::new(icon), label, self.page == page, cx).on_click(cx.listener(
			move |this, _, _, cx| {
				this.page = page;
				cx.notify();
			},
		))
	}

	fn sidebar(&self, cx: &mut Context<Self>) -> Div {
		let icon = div()
			.size_8()
			.flex_shrink_0()
			.rounded(cx.theme().radius)
			.bg(cx.theme().primary);
		let count = div()
			.text_sm()
			.text_color(cx.theme().muted_foreground)
			.child(ROWS.len().to_string());
		let items = [
			self.nav("table", IconName::Copy, "Table", Page::Table, cx)
				.child(count)
				.into_any_element(),
			self.nav("panes", IconName::PanelLeft, "Panes", Page::Panes, cx)
				.into_any_element(),
			self.nav(
				"controls",
				IconName::SquareTerminal,
				"Controls",
				Page::Controls,
				cx,
			)
			.into_any_element(),
		];
		let fold = Button::new("fold")
			.icon(Icon::new(match self.folded {
				true => IconName::ChevronRight,
				false => IconName::ChevronDown,
			}))
			.ghost()
			.xsmall()
			.on_click(cx.listener(|this, _, _, cx| {
				this.folded = !this.folded;
				cx.notify();
			}));
		let advanced = (!self.folded).then(|| {
			nav_item(
				"logs-item",
				Icon::new(IconName::FileText),
				"Logs",
				false,
				cx,
			)
			.into_any_element()
		});
		let settings = self.nav(
			"settings",
			IconName::Settings,
			"Settings",
			Page::Settings,
			cx,
		);
		sidebar(
			switcher(icon, "Gallery", "jonny-rust-ui", true, cx),
			[
				nav_group("Main", items, cx),
				nav_group_with("Advanced", fold, advanced, cx),
			],
			settings,
			cx,
		)
	}

	fn table(&self, cx: &mut Context<Self>) -> Div {
		let muted = cx.theme().muted_foreground;
		let cells = |name: AnyElement, package: AnyElement, size: AnyElement, state: AnyElement| {
			[
				div().flex_1().min_w_0().truncate().child(name),
				div().w(rems(14.)).truncate().child(package),
				div().w(rems(5.)).text_right().child(size),
				div().w(rems(7.)).child(state),
			]
		};
		let head = table_head(cx).children(cells(
			"Name".into_any_element(),
			"Package".into_any_element(),
			"Size".into_any_element(),
			"State".into_any_element(),
		));
		let rows = ROWS
			.iter()
			.enumerate()
			.map(|(ix, (name, package, size, tone, state))| {
				let badge = Badge::new(*tone, *state);
				let badge = match tone {
					Tone::Muted => badge.hollow(),
					_ => badge,
				};
				table_row(("row", ix), ROW_HEIGHT, self.selected == ix, cx)
					.on_click(cx.listener(move |this, _, _, cx| {
						this.selected = ix;
						cx.notify();
					}))
					.children(cells(
						div().font_medium().child(*name).into_any_element(),
						div()
							.mono(cx)
							.text_sm()
							.text_color(muted)
							.child(*package)
							.into_any_element(),
						div().text_sm().child(*size).into_any_element(),
						badge.into_any_element(),
					))
			})
			.collect::<Vec<_>>();
		let body = v_flex()
			.id("rows")
			.flex_1()
			.min_h_0()
			.overflow_y_scroll()
			.children(rows);
		v_flex()
			.size_full()
			.child(
				PageHeader::new("Table")
					.count(ROWS.len())
					.subtitle("Android 14 / Horizon OS v210")
					.subtitle_tooltip("Build 1234\nSecurity patch 2026-11-01")
					.refresh(
						"Refresh",
						cx.listener(|this, _, _, cx| {
							this.refreshing = true;
							cx.notify();
							cx.spawn(async move |this, cx| {
								cx.background_executor()
									.timer(std::time::Duration::from_secs(2))
									.await;
								let _ = this.update(cx, |this, cx| {
									this.refreshing = false;
									cx.notify();
								});
							})
							.detach();
						}),
					)
					.refreshing(self.refreshing),
			)
			.child(
				toolbar()
					.child(div().w(rems(16.)).child(Input::new(&self.input)))
					.child(div().flex_1())
					.child(Button::new("folder").outline().label("Install folder..."))
					.child(Button::new("apk").primary().label("Install APK...")),
			)
			.child(framed_table(head, body, ROWS.len(), ROW_HEIGHT, cx))
	}

	/// Without `body`: the panes lie on the window background themselves.
	fn panes(&self, sidebar: Div, cx: &App) -> Div {
		let list = v_flex()
			.size_full()
			.child(PageHeader::new("Data table"))
			.child(framed_data_table(&self.files, 34., cx));
		let side = v_flex().size_full().child(PageHeader::new("Details"));
		h_flex()
			.flex_1()
			.min_h_0()
			.w_full()
			.items_stretch()
			.gap_2()
			.pt_2()
			.pr_2()
			.child(sidebar)
			.child(div().flex_1().min_w_0().child(pane(list, cx)))
			.child(div().w(sidebar_width(cx)).child(pane(side, cx)))
	}

	fn controls(&self, cx: &mut Context<Self>) -> Div {
		v_flex()
			.size_full()
			.child(PageHeader::new("Controls"))
			.child(
				toolbar().child(
					TabBar::new("tabs")
						.segmented()
						.selected_index(self.tab)
						.on_click(cx.listener(|this, ix: &usize, _, cx| {
							this.tab = *ix;
							cx.notify();
						}))
						.children(["Apps", "Device", "Tools"].map(|label| Tab::new().label(label)))
						.child(Tab::new().label("Disabled").disabled(true).opacity(0.5)),
				),
			)
			.child(
				toolbar()
					.child(Button::new("primary").primary().label("Primary"))
					.child(Button::new("success").success().label("Play"))
					.child(Button::new("danger").danger().label("Delete"))
					.child(Button::new("outline").outline().label("Outline"))
					.child(Button::new("ghost").ghost().label("Ghost"))
					.child(
						Button::new("off")
							.primary()
							.disabled(true)
							.label("Disabled"),
					),
			)
			.child(
				toolbar()
					.gap_4()
					.child(
						Checkbox::new("check")
							.label("Checkbox")
							.checked(self.checked)
							.on_click(cx.listener(|this, on: &bool, _, cx| {
								this.checked = *on;
								cx.notify();
							})),
					)
					.child(
						Switch::new("switch")
							.label("Switch")
							.checked(self.on)
							.on_click(cx.listener(|this, on: &bool, _, cx| {
								this.on = *on;
								cx.notify();
							})),
					),
			)
	}

	fn look(&self, cx: &mut Context<Self>) -> AppearanceSettings {
		let gallery = cx.entity().downgrade();
		let this = gallery.clone();
		AppearanceSettings::new(self.appearance.clone(), move |next, _, cx| {
			let _ = gallery.update(cx, |gallery, cx| {
				gallery.appearance = next.clone();
				cx.notify();
			});
		})
		.languages(self.language, LANGUAGES, move |code, window, cx| {
			rust_i18n::set_locale(code.unwrap_or("en"));
			window.refresh();
			let _ = this.update(cx, |gallery, _| gallery.language = code);
		})
	}

	fn accounts(&self) -> Div {
		let check = || Button::new("check-key").outline().label("Check");
		let key = h_flex()
			.gap_2()
			.child(Input::new(&self.input))
			.child(check());
		v_flex()
			.gap_6()
			.child(setting_group(
				Some("CurseForge".into()),
				[Setting::new("API key", key)
					.hint("Get one at console.curseforge.com and paste it here.")
					.into_any_element()],
			))
			.child(setting_group(
				Some("Patreon".into()),
				[Setting::new(
					"Sign in",
					Button::new("patreon").outline().label("Import..."),
				)
				.into_any_element()],
			))
	}

	fn settings(&self, cx: &mut Context<Self>) -> SettingsPage {
		let gallery = cx.entity().downgrade();
		let content = match self.section {
			0 => self.look(cx).into_any_element(),
			1 => self.accounts().into_any_element(),
			_ => setting_group(
				None,
				[Setting::new(
					"Updates",
					Checkbox::new("updates")
						.label("Check for a new version at start")
						.checked(true),
				)
				.into_any_element()],
			)
			.into_any_element(),
		};
		let sections = [
			Section::look(),
			Section::new(Icon::new(IconName::User), "Accounts"),
			Section::app(),
		];
		let page = SettingsPage::new(sections, self.section, content, move |ix, _, cx| {
			let _ = gallery.update(cx, |gallery, cx| {
				gallery.section = ix;
				cx.notify();
			});
		});
		match self.section {
			1 => page.footer(
				h_flex()
					.gap_2()
					.child(Button::new("save").primary().label("Save"))
					.child(Button::new("revert").ghost().label("Revert")),
			),
			_ => page,
		}
	}
}

impl Render for Gallery {
	fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
		let sidebar = self.sidebar(cx);
		let main = match self.page {
			Page::Table => body(sidebar, self.table(cx), cx),
			Page::Panes => self.panes(sidebar, cx),
			Page::Controls => body(sidebar, self.controls(cx), cx),
			Page::Settings => body(sidebar, self.settings(cx), cx),
		};
		let online = h_flex()
			.gap_1p5()
			.child(dot(Tone::Success, cx))
			.child("Quest 3S");
		v_flex()
			.relative()
			.size_full()
			.bg(cx.theme().sidebar)
			.text_color(cx.theme().foreground)
			.child(main)
			.child(
				status_bar(cx)
					.child(online)
					.child(status_item(
						Some(Icon::new(IconName::HardDrive)),
						"91.6 of 105.5 GB free",
					))
					.child(div().flex_1())
					.child(
						Button::new("logs")
							.ghost()
							.xsmall()
							.icon(Icon::new(IconName::FileText))
							.label("Logs"),
					)
					.child(
						div()
							.text_color(cx.theme().muted_foreground)
							.child(concat!("v", env!("CARGO_PKG_VERSION"))),
					),
			)
			.child(drop_highlight(cx))
	}
}

fn main() {
	let accent = match std::env::args().nth(1).as_deref() {
		Some("red") => Accent::RED,
		Some("orange") => Accent::ORANGE,
		Some("green") => Accent::GREEN,
		_ => Accent::BLUE,
	};
	let language = std::env::args()
		.nth(2)
		.and_then(|arg| LANGUAGES.iter().find(|(code, _)| *code == arg))
		.map(|(code, _)| *code);
	rust_i18n::set_locale(language.unwrap_or("en"));
	gpui_kit::application()
		.with_assets(gpui_kit::assets::Assets)
		.run(move |cx: &mut App| {
			gpui_kit::init(cx);
			let name = "Gallery";
			theme::install(Brand { name, accent }, cx);
			let options = WindowOptions {
				window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
					None,
					size(px(1100.), px(720.)),
					cx,
				))),
				titlebar: Some(TitlebarOptions {
					title: Some(name.into()),
					..Default::default()
				}),
				..Default::default()
			};
			gpui_kit::open_window(options, cx, |window, cx| {
				let appearance = Appearance::default();
				theme::apply(&appearance, window, cx);
				let input = cx.new(|cx| InputState::new(window, cx).placeholder("Filter"));
				let files = cx.new(|cx| TableState::new(Files, window, cx));
				cx.new(|_| Gallery {
					page: Page::Table,
					section: 0,
					language,
					appearance,
					input,
					files,
					tab: 0,
					selected: 1,
					folded: false,
					refreshing: false,
					checked: true,
					on: true,
				})
			})
			.expect("open window");
			cx.on_window_closed(|cx, _| cx.quit()).detach();
			cx.activate(true);
		});
}
