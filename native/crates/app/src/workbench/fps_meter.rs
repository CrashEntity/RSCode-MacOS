use gpui::{Context, Render, Window, div, prelude::*, px, rgb, rgba};
use std::time::Duration;

pub(super) struct Meter;

impl Meter {
    pub(super) fn new(cx: &mut Context<Self>) -> Self {
        if cfg!(all(windows, not(test))) {
            cx.spawn(async move |meter, cx| {
                loop {
                    cx.background_executor()
                        .timer(Duration::from_millis(250))
                        .await;
                    if meter.update(cx, |_, cx| cx.notify()).is_err() {
                        break;
                    }
                }
            })
            .detach();
        }
        Self
    }
}

impl Render for Meter {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (fps, peak) = window.recent_frame_stats();
        let color = if peak >= 33.3 {
            0xff8089
        } else if peak >= 16.7 {
            0xffcc79
        } else {
            0x97eabf
        };
        let rate = if fps <= 5 && peak < 33.3 {
            "--".to_owned()
        } else {
            fps.to_string()
        };
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(10.))
            .bg(rgba(0xffffff12))
            .text_color(rgb(color))
            .text_size(px(11.))
            .child(format!("{rate} FPS   MAX {peak:.1} ms"))
    }
}
