//! A window with the common widgets, to check the look without any app.
//!
//! `cargo run --example gallery -- red` (blue, red, orange or green)

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{ActiveTheme, Disableable, h_flex, v_flex};
use gpui_kit::*;
use jonny_rust_ui::theme::{self, Accent, Appearance, Brand, Mode, Mono};

struct Gallery {
	input: Entity<InputState>,
	tab: usize,
	checked: bool,
	on: bool,
}

impl Gallery {
	fn schemes(&self, dark: bool, cx: &App) -> Div {
		let buttons = theme::schemes(cx).iter().filter(|s| s.dark == dark);
		h_flex().flex_wrap().gap_2().children(buttons.map(|scheme| {
			let name = scheme.name.clone();
			Button::new(SharedString::from(name.clone()))
				.label(name.clone())
				.outline()
				.on_click(move |_, window, cx| {
					let mode = if dark { Mode::Dark } else { Mode::Light };
					let appearance = Appearance {
						mode,
						dark_scheme: &name,
						light_scheme: &name,
					};
					theme::apply(appearance, window, cx);
				})
		}))
	}
}

impl Render for Gallery {
	fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
		let scale = theme::scale(cx);
		let step = |id: &'static str, label: &'static str, by: f32| {
			Button::new(id)
				.label(label)
				.outline()
				.on_click(move |_, _, cx| theme::set_scale(theme::scale(cx) + by, cx))
		};
		let panel = v_flex()
			.size_full()
			.gap_4()
			.p_5()
			.rounded(cx.theme().radius_lg)
			.border_1()
			.border_color(cx.theme().border)
			.bg(cx.theme().background)
			.child(
				TabBar::new("tabs")
					.segmented()
					.selected_index(self.tab)
					.on_click(cx.listener(|this, ix: &usize, _, cx| {
						this.tab = *ix;
						cx.notify();
					}))
					.children(["Apps", "Device", "Tools"].map(|label| Tab::new().label(label))),
			)
			.child(
				h_flex()
					.flex_wrap()
					.gap_2()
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
			.child(div().w(px(280.)).child(Input::new(&self.input)))
			.child(
				h_flex()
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
					)
					.child(Tag::success().child("done"))
					.child(Tag::danger().child("failed"))
					.child(Tag::primary().outline().child("update")),
			)
			.child(
				div()
					.text_color(cx.theme().muted_foreground)
					.mono(cx)
					.child("com.example.app /mnt/hdd/.../common"),
			)
			.child(self.schemes(true, cx))
			.child(self.schemes(false, cx))
			.child(
				h_flex()
					.gap_2()
					.child(step("smaller", "-", -0.1))
					.child(format!("{:.0}%", scale * 100.))
					.child(step("bigger", "+", 0.1)),
			);
		div()
			.size_full()
			.p_2()
			.bg(cx.theme().sidebar)
			.text_color(cx.theme().foreground)
			.child(panel)
	}
}

fn main() {
	let accent = match std::env::args().nth(1).as_deref() {
		Some("red") => Accent::RED,
		Some("orange") => Accent::ORANGE,
		Some("green") => Accent::GREEN,
		_ => Accent::BLUE,
	};
	gpui_kit::application()
		.with_assets(gpui_kit::assets::Assets)
		.run(move |cx: &mut App| {
			gpui_kit::init(cx);
			let name = "Gallery";
			theme::install(Brand { name, accent }, cx);
			let options = WindowOptions {
				window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
					None,
					size(px(900.), px(680.)),
					cx,
				))),
				..Default::default()
			};
			gpui_kit::open_window(options, cx, |window, cx| {
				theme::apply(Appearance::default(), window, cx);
				let input = cx.new(|cx| InputState::new(window, cx).placeholder("Filter"));
				cx.new(|_| Gallery {
					input,
					tab: 0,
					checked: true,
					on: true,
				})
			})
			.expect("open window");
			cx.on_window_closed(|cx, _| cx.quit()).detach();
			cx.activate(true);
		});
}
