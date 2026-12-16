use crate::test;
use futures::channel::oneshot;
use gpui::{
    AnyWindowHandle, AppContext, AsyncApp, Bounds, EmptyView, WindowBounds, WindowHandle,
    WindowOptions, point, px, size,
};

fn window_options() -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
            point(px(40.), px(40.)),
            size(px(360.), px(240.)),
        ))),
        show: cfg!(any(target_os = "linux", target_os = "freebsd")),
        focus: false,
        ..Default::default()
    }
}

pub(crate) async fn open_window(cx: &mut AsyncApp) -> WindowHandle<EmptyView> {
    cx.open_window(window_options(), |_, cx| cx.new(|_| EmptyView))
        .await
        .unwrap()
}

#[test]
async fn windowed_bounds_describe_the_open_frame(cx: &mut AsyncApp) {
    let handle = open_window(cx).await;
    let (frame, restore, viewport) = handle
        .update(cx, |_, window, _| {
            (
                window.bounds(),
                window.window_bounds(),
                window.viewport_size(),
            )
        })
        .unwrap();
    // The compositor controls placement, and the frame may include native decorations.
    assert_eq!(restore, WindowBounds::Windowed(frame));
    assert!(viewport.width > px(0.) && viewport.height > px(0.));
    assert!(frame.size.width >= viewport.width && frame.size.height >= viewport.height);
}

#[test]
async fn closing_one_window_keeps_the_other_usable(cx: &mut AsyncApp) {
    let first = AnyWindowHandle::from(open_window(cx).await);
    let second = AnyWindowHandle::from(open_window(cx).await);
    assert_ne!(first, second);
    let (send, closed) = oneshot::channel();
    let mut send = Some(send);
    let _subscription = cx.update(|cx| {
        cx.on_window_closed(move |_, id| {
            if let Some(send) = send.take() {
                let _ = send.send(id);
            }
        })
    });
    first
        .update(cx, |_, window, _| window.remove_window())
        .unwrap();
    assert_eq!(cx.update(|cx| cx.windows()), vec![second]);
    assert_eq!(closed.await.unwrap(), first.window_id());
    assert!(first.update(cx, |_, _, _| ()).is_err());
    let viewport = second
        .update(cx, |_, window, _| window.viewport_size())
        .unwrap();
    assert!(viewport.width > px(0.) && viewport.height > px(0.));
}

#[test]
async fn resize_updates_viewport(cx: &mut AsyncApp) {
    let handle = open_window(cx).await;
    let (send, resized) = oneshot::channel();
    let requested = size(px(480.), px(320.));
    let _subscription = handle
        .update(cx, |_, window, cx| {
            let mut send = Some(send);
            let subscription = cx.observe_window_bounds(window, move |_, window, _| {
                // A compositor can deliver an initial configure or move before our resize.
                if window.viewport_size() == requested
                    && let Some(send) = send.take()
                {
                    let _ = send.send((window.bounds(), window.window_bounds()));
                }
            });
            window.resize(requested);
            subscription
        })
        .unwrap();
    let (frame, restore) = resized.await.unwrap();
    assert_eq!(restore, WindowBounds::Windowed(frame));
}
