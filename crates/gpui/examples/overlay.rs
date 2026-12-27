//! A transparent, always-on-top overlay driven from a normal control window.
//!
//! Run with `cargo run -p gpui --example overlay` (on a Mac without the Metal Toolchain, add
//! `--features gpui_platform/runtime_shaders`).

#![cfg_attr(target_family = "wasm", no_main)]

use gpui_scheduler::Instant;

use gpui::{
    App, Bounds, Context, Entity, MouseButton, MouseDownEvent, Pixels, Point, ResizeEdge,
    SharedString, Window, WindowBackgroundAppearance, WindowBounds, WindowHandle, WindowKind,
    WindowOptions, div,
    overlay::{OverlayOptions, OverlayPresentation, TaskbarPresence},
    point,
    prelude::*,
    px, rgb, rgba, size,
};
use gpui_platform::application;

const OVERLAY_SIZE: gpui::Size<Pixels> = size(px(320.), px(120.));
const BUTTON_SIZE: gpui::Size<Pixels> = size(px(100.), px(32.));
const BUTTON_ORIGIN: Point<Pixels> = point(px(212.), px(8.));
const EDGE: Pixels = px(8.);

fn button_bounds() -> Bounds<Pixels> {
    Bounds::new(BUTTON_ORIGIN, BUTTON_SIZE)
}

struct OverlayView {
    started: Instant,
    clicks: usize,
    // Only when unlocked can the overlay be moved and resized from its own edges.
    unlocked: bool,
}

impl OverlayView {
    fn edge_at(position: Point<Pixels>, window: &Window) -> Option<ResizeEdge> {
        let size = window.viewport_size();
        let (left, right) = (position.x < EDGE, position.x > size.width - EDGE);
        let (top, bottom) = (position.y < EDGE, position.y > size.height - EDGE);
        match (left, right, top, bottom) {
            (true, _, true, _) => Some(ResizeEdge::TopLeft),
            (_, true, true, _) => Some(ResizeEdge::TopRight),
            (true, _, _, true) => Some(ResizeEdge::BottomLeft),
            (_, true, _, true) => Some(ResizeEdge::BottomRight),
            (true, _, _, _) => Some(ResizeEdge::Left),
            (_, true, _, _) => Some(ResizeEdge::Right),
            (_, _, true, _) => Some(ResizeEdge::Top),
            (_, _, _, true) => Some(ResizeEdge::Bottom),
            _ => None,
        }
    }
}

impl Render for OverlayView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Overlays are never throttled while inactive, so this keeps animating at 60 FPS.
        window.request_animation_frame();
        let ticks = (self.started.elapsed().as_secs_f32() * 60.0) as u64;

        div()
            .size_full()
            .relative()
            .bg(rgba(0x101820cc))
            .rounded_lg()
            .text_color(rgb(0xffffff))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, _cx| {
                    if !this.unlocked {
                        return;
                    }
                    // The drag state is cleared before the app's mouse-down handler runs, so
                    // start the resize here rather than on mouse move.
                    match Self::edge_at(event.position, window) {
                        Some(edge) => window.start_window_resize(edge),
                        None => window.start_window_move(),
                    }
                }),
            )
            .child(
                div()
                    .absolute()
                    .size_full()
                    .border_1()
                    .border_color(rgb(0x4aa3ff))
                    .rounded_lg(),
            )
            .child(
                div()
                    .absolute()
                    .left(px(16.))
                    .top(px(16.))
                    .text_xl()
                    .child(SharedString::from(format!("frame {ticks}"))),
            )
            .child(
                div()
                    .id("overlay-button")
                    .absolute()
                    .left(BUTTON_ORIGIN.x)
                    .top(BUTTON_ORIGIN.y)
                    .w(BUTTON_SIZE.width)
                    .h(BUTTON_SIZE.height)
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(rgb(0x2f6fed))
                    .rounded_md()
                    .child(SharedString::from(format!("Clic aquí ({})", self.clicks)))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clicks += 1;
                        cx.notify();
                    })),
            )
    }
}

enum Mode {
    Locked,
    ButtonOnly,
    Unlocked,
}

struct ControlView {
    overlay: WindowHandle<OverlayView>,
    status: SharedString,
}

impl ControlView {
    fn apply(&mut self, mode: Mode, cx: &mut Context<Self>) {
        let (label, unlocked) = match mode {
            Mode::Locked => ("Bloqueado: el overlay no recibe clics", false),
            Mode::ButtonOnly => ("Solo el botón recibe clics", false),
            Mode::Unlocked => ("Desbloqueado: arrastra el overlay o sus bordes", true),
        };
        let result = self.overlay.update(cx, |view, window, cx| {
            match mode {
                Mode::Locked => window.set_input_region(Some(&[])),
                Mode::ButtonOnly => window.set_input_region(Some(&[button_bounds()])),
                Mode::Unlocked => window.set_input_region(None),
            }
            view.unlocked = unlocked;
            cx.notify();
        });
        self.status = match result {
            Ok(()) => label.into(),
            Err(error) => format!("el overlay ya no existe: {error:#}").into(),
        };
        cx.notify();
    }

    fn button(
        &self,
        id: &'static str,
        label: &'static str,
        mode: fn() -> Mode,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .id(id)
            .px_3()
            .py_1()
            .bg(rgb(0x3a3a3a))
            .hover(|style| style.bg(rgb(0x4a4a4a)))
            .rounded_md()
            .cursor_pointer()
            .child(label)
            .on_click(cx.listener(move |this, _, _, cx| this.apply(mode(), cx)))
    }
}

impl Render for ControlView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .bg(rgb(0x2e2e2e))
            .text_color(rgb(0xffffff))
            .child(self.status.clone())
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(self.button("lock", "Bloquear", || Mode::Locked, cx))
                    .child(self.button("button-only", "Solo botón", || Mode::ButtonOnly, cx))
                    .child(self.button("unlock", "Desbloquear", || Mode::Unlocked, cx)),
            )
    }
}

fn run_example() {
    application().run(|cx: &mut App| {
        let overlay = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    point(px(100.), px(100.)),
                    OVERLAY_SIZE,
                ))),
                titlebar: None,
                kind: WindowKind::Overlay(OverlayOptions {
                    taskbar: TaskbarPresence::Grouped,
                    // The counter animates every frame, so `Immediate` wouldn't
                    // lower its latency. Overlays that redraw on data use it.
                    presentation: OverlayPresentation::Synced,
                }),
                window_background: WindowBackgroundAppearance::Transparent,
                ..Default::default()
            },
            |_, cx| {
                cx.new(|_| OverlayView {
                    started: Instant::now(),
                    clicks: 0,
                    unlocked: true,
                })
            },
        );

        cx.spawn(async move |cx| {
            let overlay = overlay.await?;
            cx.update(|cx| {
                let bounds = Bounds::centered(None, size(px(420.), px(140.)), cx);
                cx.open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(bounds)),
                        ..Default::default()
                    },
                    move |_, cx| -> Entity<ControlView> {
                        cx.new(|_| ControlView {
                            overlay,
                            status: "Desbloqueado por defecto".into(),
                        })
                    },
                )
                .detach_and_log_err(cx);
                cx.activate(true);
            });
            anyhow::Ok(())
        })
        .detach_and_log_err(cx);
    });
}

#[cfg(not(target_family = "wasm"))]
fn main() {
    run_example();
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    gpui_platform::web_init();
    run_example();
}
