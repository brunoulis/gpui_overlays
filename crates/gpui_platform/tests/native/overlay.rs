use crate::{desktop::window_options, test, transition::open_with_options};
use futures::channel::oneshot;
use gpui::{
    AsyncApp, Bounds, EmptyView, Pixels, WindowHandle, WindowKind, WindowOptions,
    overlay::OverlayOptions, point, px, size,
};

fn overlay_options() -> WindowOptions {
    WindowOptions {
        kind: WindowKind::Overlay(OverlayOptions::default()),
        // An overlay must ignore both: it never takes focus.
        focus: true,
        show: true,
        ..window_options()
    }
}

async fn wait_until_active(handle: WindowHandle<EmptyView>, cx: &mut AsyncApp) {
    let (send, activated) = oneshot::channel();
    let subscription = handle
        .update(cx, |_, window, cx| {
            if window.is_window_active() {
                return None;
            }
            let mut send = Some(send);
            Some(cx.observe_window_activation(window, move |_, window, _| {
                if window.is_window_active()
                    && let Some(send) = send.take()
                {
                    let _ = send.send(());
                }
            }))
        })
        .unwrap();
    if let Some(_subscription) = subscription {
        activated.await.unwrap();
    }
}

async fn next_frame(handle: WindowHandle<EmptyView>, cx: &mut AsyncApp) -> bool {
    let (send, frame) = oneshot::channel();
    handle
        .update(cx, |_, window, _| {
            window.on_next_frame(move |window, _| {
                let _ = send.send(window.is_window_active());
            });
        })
        .unwrap();
    frame.await.unwrap()
}

async fn open_active_normal_window(cx: &mut AsyncApp) -> WindowHandle<EmptyView> {
    // A window becomes key only while its application is active.
    cx.update(|cx| cx.activate(true));
    let normal = open_with_options(
        WindowOptions {
            focus: true,
            show: true,
            ..window_options()
        },
        cx,
    )
    .await;
    wait_until_active(normal, cx).await;
    normal
}

fn is_active(handle: WindowHandle<EmptyView>, cx: &mut AsyncApp) -> bool {
    handle
        .update(cx, |_, window, _| window.is_window_active())
        .unwrap()
}

#[test]
async fn overlay_never_becomes_active(cx: &mut AsyncApp) {
    let normal = open_active_normal_window(cx).await;

    let overlay = open_with_options(overlay_options(), cx).await;
    // Showing alone never asks the overlay to take focus; an explicit request does.
    overlay
        .update(cx, |_, window, _| window.activate_window())
        .unwrap();
    // Let the queued activation run before sampling the next frame.
    cx.foreground_executor().spawn(async {}).await;
    assert!(!next_frame(overlay, cx).await, "the overlay became active");
    assert!(
        is_active(normal, cx),
        "the overlay took activation from the normal window"
    );
}

#[test]
async fn hidden_overlay_shown_by_activation_stays_inactive(cx: &mut AsyncApp) {
    let normal = open_active_normal_window(cx).await;
    let overlay = open_with_options(
        WindowOptions {
            show: false,
            ..overlay_options()
        },
        cx,
    )
    .await;
    overlay
        .update(cx, |_, window, _| window.activate_window())
        .unwrap();
    cx.foreground_executor().spawn(async {}).await;
    // A frame arrives once activation has shown the overlay.
    assert!(!next_frame(overlay, cx).await, "the overlay became active");
    assert!(
        is_active(normal, cx),
        "showing the overlay took activation from the normal window"
    );
}

#[test]
async fn overlay_renders_without_focus(cx: &mut AsyncApp) {
    let overlay = open_with_options(overlay_options(), cx).await;
    for frame in 0..2 {
        assert!(
            !next_frame(overlay, cx).await,
            "the overlay was active in frame {frame}"
        );
    }
}

fn partial_region() -> Bounds<Pixels> {
    Bounds::new(point(px(10.), px(10.)), size(px(20.), px(20.)))
}

#[test]
async fn input_region_round_trips_on_overlay(cx: &mut AsyncApp) {
    let overlay = open_with_options(overlay_options(), cx).await;
    for region in [Some(&[][..]), Some(&[partial_region()][..]), None] {
        overlay
            .update(cx, |_, window, _| window.set_input_region(region))
            .unwrap();
        next_frame(overlay, cx).await;
    }
}

#[test]
async fn closing_overlay_with_partial_region(cx: &mut AsyncApp) {
    let other = open_with_options(overlay_options(), cx).await;
    let overlay = open_with_options(overlay_options(), cx).await;
    overlay
        .update(cx, |_, window, _| {
            window.set_input_region(Some(&[partial_region()]))
        })
        .unwrap();
    next_frame(overlay, cx).await;
    overlay
        .update(cx, |_, window, _| window.remove_window())
        .unwrap();
    // Cursor tracking runs at about the frame rate, so it would tick on the closed window.
    for _ in 0..3 {
        next_frame(other, cx).await;
    }
    assert!(
        !gpui::platform_poisoned(),
        "a platform callback panicked after the overlay closed"
    );
}
