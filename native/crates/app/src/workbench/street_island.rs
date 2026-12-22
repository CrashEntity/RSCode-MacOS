//! Local Windows media overlay for the RSCode-MacOS fork. The worker never reads browser tabs.
use super::Workbench;
use gpui::{AnyElement, Context, Window};

#[derive(Default)]
pub(super) struct Island {
    pub(super) search: bool,
    active: bool,
    transition: Option<gpui::Entity<Capsule>>,
    #[cfg(all(windows, not(test)))]
    view: Option<gpui::Entity<player::Player>>,
}

// Keep frame requests local. Notifying Workbench here invalidates every cached panel.
struct Capsule {
    owner: gpui::WeakEntity<Workbench>,
    from: f32,
    opening: bool,
    start: std::time::Instant,
}
const MORPH_MS: u64 = 185;

impl Capsule {
    fn fraction(&self) -> f32 {
        let t = (self.start.elapsed().as_secs_f32() * 1000. / MORPH_MS as f32).min(1.);
        let target = if self.opening { 1. } else { 0. };
        self.from + (target - self.from) * (1. - (1. - t).powi(3))
    }
}
impl gpui::Render for Capsule {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        use gpui::{div, prelude::*, px, rgb};
        let screen = f32::from(window.viewport_size().width);
        let mix = self.fraction();
        if self.start.elapsed().as_millis() < MORPH_MS as u128 {
            window.request_animation_frame();
        }
        let width = 224. + (super::quick_input_view::widget_width(screen) - 224.) * mix;
        let header = self
            .owner
            .update(cx, |wb, cx| wb.island_header(window, cx))
            .ok()
            .flatten();
        div()
            .absolute()
            .top(px(3.))
            .left(px((screen - width) * 0.5))
            .w(px(width))
            .h(px(29. + 12. * mix))
            .rounded(px(14.5 + 6. * mix))
            .overflow_hidden()
            .occlude()
            .bg(rgb(0x030304))
            .child(div().w_full().opacity(mix).children(header))
    }
}

impl Workbench {
    pub(super) fn island_transition(&self) -> bool {
        self.street_island.transition.is_some()
    }
    pub(super) fn update_island_search(
        &mut self,
        here: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use gpui::AppContext;
        if !self.street_island.search && !self.street_island.active {
            return;
        }
        let eligible = here
            && self.glass()
            && self.shows_custom_title_bar(window)
            && self.music_visible(f32::from(window.viewport_size().width), cx);
        let opening =
            self.street_island.search && eligible && self.quick_inputs.current().is_some();
        self.street_island.search = opening;
        if self.street_island.active == opening {
            return;
        }
        self.street_island.active = opening;
        let from = self
            .street_island
            .transition
            .take()
            .map(|v| v.read(cx).fraction())
            .unwrap_or(if opening { 0. } else { 1. });
        if !eligible || self.is_motion_reduced() {
            return;
        }
        let owner = cx.weak_entity();
        let animation = cx.new(|_| Capsule {
            owner,
            from,
            opening,
            start: std::time::Instant::now(),
        });
        let token = animation.entity_id();
        self.street_island.transition = Some(animation);
        cx.spawn(async move |wb, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(MORPH_MS))
                .await;
            let _ = wb.update(cx, |wb, cx| {
                if wb
                    .street_island
                    .transition
                    .as_ref()
                    .is_some_and(|a| a.entity_id() == token)
                {
                    wb.street_island.transition = None;
                    wb.redraw_root(cx);
                }
            });
        })
        .detach();
    }

    pub(super) fn music_visible(&self, width: f32, cx: &Context<Self>) -> bool {
        #[cfg(all(windows, not(test)))]
        {
            width >= 640.
                && !self.theme.kind.is_high_contrast()
                && self
                    .street_island
                    .view
                    .as_ref()
                    .is_some_and(|v| v.read(cx).visible())
        }
        #[cfg(any(not(windows), test))]
        {
            let _ = (width, cx);
            false
        }
    }

    pub(super) fn street_island_widget(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        #[cfg(all(windows, not(test)))]
        {
            use gpui::{AppContext, IntoElement};
            if !self.shows_custom_title_bar(window)
                || self.theme.kind.is_high_contrast()
                || f32::from(window.viewport_size().width) < 640.
            {
                return None;
            }
            if let Some(animation) = &self.street_island.transition {
                use gpui::{AnyView, StyleRefinement, Styled, px};
                let style = StyleRefinement::default()
                    .absolute()
                    .top_0()
                    .left_0()
                    .w_full()
                    .h(px(48.));
                return Some(
                    AnyView::from(animation.clone())
                        .cached(style)
                        .into_any_element(),
                );
            }
            if self.street_island.search {
                return None;
            }
            let parent = cx.weak_entity();
            let view = self
                .street_island
                .view
                .get_or_insert_with(|| cx.new(|cx| player::Player::new(parent, cx)));
            Some(view.clone().into_any_element())
        }
        #[cfg(any(not(windows), test))]
        {
            let _ = (&self.street_island, window, cx);
            None
        }
    }
}

#[cfg(all(windows, not(test)))]
mod player {
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    use futures::{StreamExt, channel::mpsc};
    use gpui::{Context, Image, ImageFormat, Render, Window, div, img, prelude::*, px, rgb, rgba};
    use serde::Deserialize;
    use std::{
        io::{BufRead, BufReader, Write},
        os::windows::process::CommandExt,
        path::PathBuf,
        process::{Command, Stdio},
        sync::{Arc, mpsc as sync},
        time::{Duration, Instant},
    };

    #[derive(Deserialize, Default, PartialEq)]
    #[serde(default)]
    struct Track {
        title: String,
        artist: String,
        app: String,
        art: String,
        playing: bool,
        toggle: bool,
        seek: bool,
        prev: bool,
        next: bool,
        position: f64,
        duration: f64,
    }

    // One persistent, hidden process per window. Dropping the view closes the command channel.
    fn worker(commands: sync::Receiver<String>, mut updates: mpsc::Sender<Track>) {
        let Some(root) = std::env::var_os("SystemRoot") else {
            return;
        };
        let Ok(mut process) = Command::new(
            PathBuf::from(root).join(r"System32\WindowsPowerShell\v1.0\powershell.exe"),
        )
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            include_str!("street_island/media.ps1"),
        ])
        .creation_flags(0x0800_0000)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn() else {
            return;
        };
        if let (Some(mut input), Some(output)) = (process.stdin.take(), process.stdout.take()) {
            let mut lines = BufReader::new(output).lines();
            let mut command = String::from("get");
            loop {
                if writeln!(input, "{command}").is_err() {
                    break;
                }
                let Some(Ok(line)) = lines.next() else { break };
                let track = serde_json::from_str(&line).unwrap_or_default();
                if let Err(error) = updates.try_send(track)
                    && error.is_disconnected()
                {
                    break;
                }
                command = match commands.recv_timeout(Duration::from_millis(950)) {
                    Ok(action) => action,
                    Err(sync::RecvTimeoutError::Timeout) => "get".to_owned(),
                    Err(sync::RecvTimeoutError::Disconnected) => break,
                };
            }
        }
        let _ = process.kill();
        let _ = process.wait();
    }

    struct Ticker {
        text: String,
        family: String,
        size: f32,
        start: Instant,
    }

    impl Render for Ticker {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let font = gpui::Font {
                weight: gpui::FontWeight::BOLD,
                ..gpui::font(self.family.clone())
            };
            let run = gpui::TextRun {
                len: self.text.len(),
                font,
                color: gpui::white(),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let line = window.text_system().shape_line(
                self.text.clone().into(),
                px(self.size),
                &[run],
                None,
            );
            let elapsed = self.start.elapsed().as_secs_f32();
            let motion = !cx.reduce_motion();
            div().size_full().overflow_hidden().child(
                gpui::canvas(
                    |_, _, _| (),
                    move |bounds, _, window, cx| {
                        let w = f32::from(line.width);
                        let scroll = motion && w > f32::from(bounds.size.width) + 0.5;
                        let stride = w + 32.;
                        let offset = if scroll {
                            window.request_animation_frame();
                            ((elapsed % (stride / 36. + 1.3)) - 1.3).max(0.) * 36.
                        } else {
                            0.
                        };
                        for delta in [0., stride] {
                            if delta - offset >= f32::from(bounds.size.width)
                                || (!scroll && delta > 0.)
                            {
                                break;
                            }
                            let origin =
                                gpui::point(bounds.origin.x + px(delta - offset), bounds.origin.y);
                            let _ = line.paint(
                                origin,
                                bounds.size.height,
                                gpui::TextAlign::Left,
                                None,
                                window,
                                cx,
                            );
                        }
                    },
                )
                .size_full(),
            )
        }
    }

    struct Wave {
        playing: bool,
        epoch: Instant,
    }
    impl Render for Wave {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let active = self.playing && !cx.reduce_motion();
            if active {
                window.request_animation_frame();
            }
            let t = self.epoch.elapsed().as_secs_f32();
            gpui::canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    for i in 0..5 {
                        let k = i as f32;
                        let h = if active {
                            8. + 5. * (t * (8. + k * 0.68) + k * 1.72).sin()
                        } else {
                            3.
                        };
                        let origin = gpui::point(
                            bounds.origin.x + px(k * 4.),
                            bounds.origin.y + px((15. - h) * 0.5),
                        );
                        let rect = gpui::Bounds::new(origin, gpui::size(px(2.), px(h)));
                        window.paint_quad(gpui::fill(rect, rgb(0xff88ac)).corner_radii(px(1.)));
                    }
                },
            )
            .size_full()
        }
    }

    pub(super) struct Player {
        wave: gpui::Entity<Wave>,
        ticker: gpui::Entity<Ticker>,
        track: Track,
        cover: Option<Arc<Image>>,
        commands: sync::SyncSender<String>,
        seek_bounds: std::rc::Rc<std::cell::Cell<gpui::Bounds<gpui::Pixels>>>,
        preview: Option<f32>,
        expanded: bool,
        start: Instant,
        from: f32,
        amount: f32,
    }

    impl Player {
        fn scrub(&mut self, x: gpui::Pixels, commit: bool, cx: &mut Context<Self>) {
            let b = self.seek_bounds.get();
            let f = (f32::from(x - b.left()) / f32::from(b.size.width).max(1.)).clamp(0., 1.);
            if commit {
                self.preview = None;
                let _ = self
                    .commands
                    .try_send(format!("seek:{}", (f * 1000000.).round() as u32));
            } else {
                self.preview = Some(f);
            }
            cx.notify();
        }

        pub(super) fn visible(&self) -> bool {
            !self.track.app.is_empty()
        }

        pub(super) fn new(
            parent: gpui::WeakEntity<super::Workbench>,
            cx: &mut Context<Self>,
        ) -> Self {
            let (commands, rx) = sync::sync_channel(3);
            let (tx, mut updates) = mpsc::channel(1);
            let _ = std::thread::Builder::new()
                .name("street-media".into())
                .spawn(move || worker(rx, tx));
            cx.spawn(async move |view, cx| {
                while let Some(track) = updates.next().await {
                    if view
                        .update(cx, |player, cx| {
                            if player.track == track {
                                return;
                            }
                            if player.track.art != track.art {
                                player.cover = STANDARD
                                    .decode(&track.art)
                                    .ok()
                                    .filter(|bytes| !bytes.is_empty())
                                    .map(|bytes| {
                                        Arc::new(Image::from_bytes(ImageFormat::Jpeg, bytes))
                                    });
                            }
                            if !track.seek || player.track.title != track.title {
                                player.preview = None;
                            }
                            if track.app.is_empty() {
                                player.expanded = false;
                                player.amount = 0.;
                                player.from = 0.;
                            }
                            let refresh = player.expanded
                                || player.track.title != track.title
                                || player.track.app != track.app
                                || player.track.art != track.art
                                || player.track.playing != track.playing;
                            if player.track.app.is_empty() != track.app.is_empty() {
                                let _ = parent.update(cx, |wb, cx| {
                                    wb.notify_parts(
                                        &[super::super::part_view::CachedPart::TitleBar],
                                        cx,
                                    )
                                });
                            }
                            if player.track.playing != track.playing {
                                player.wave.update(cx, |wave, cx| {
                                    wave.playing = track.playing;
                                    cx.notify();
                                });
                            }
                            player.track = track;
                            if refresh {
                                cx.notify()
                            }
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            })
            .detach();
            static ONEST: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
            let loaded = *ONEST.get_or_init(|| {
                cx.text_system()
                    .add_fonts(vec![std::borrow::Cow::Borrowed(
                        include_bytes!("fonts/onest/Onest-Bold.ttf").as_slice(),
                    )])
                    .is_ok()
            });
            let family = if loaded { "Onest" } else { "Segoe UI" }.to_owned();
            Self {
                wave: cx.new(|_| Wave {
                    playing: false,
                    epoch: Instant::now(),
                }),
                ticker: cx.new(|_| Ticker {
                    text: String::new(),
                    family,
                    size: 12.,
                    start: Instant::now(),
                }),
                commands,
                track: Track::default(),
                cover: None,
                seek_bounds: Default::default(),
                preview: None,
                expanded: false,
                start: Instant::now(),
                from: 0.,
                amount: 0.,
            }
        }
    }

    fn clock(seconds: f64) -> String {
        let n = seconds.max(0.) as u64;
        format!("{}:{:02}", n / 60, n % 60)
    }

    impl Render for Player {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let t = &self.track;
            if t.app.is_empty() {
                return div().absolute().into_any_element();
            }
            let target = if self.expanded { 1. } else { 0. };
            let phase = (self.start.elapsed().as_secs_f32() / 0.36).min(1.);
            self.amount = target + (self.from - target) * (1. - phase).powi(3);
            if phase < 1. && self.from != target {
                window.request_animation_frame()
            }
            let a = self.amount;
            let w = 224. + 152. * a;
            let h = 29. + 167. * a;
            let size = 21. + 41. * a;
            let cover = div()
                .size(px(size))
                .flex_none()
                .rounded(px(7. + a * 7.))
                .overflow_hidden()
                .bg(rgb(0xbf507f))
                .flex()
                .items_center()
                .justify_center();
            let cover = match &self.cover {
                Some(image) => {
                    cover.child(img(image.clone()).size(px(size)).rounded(px(7. + a * 7.)))
                }
                None => cover.child("♪"),
            };
            let title = if t.title.is_empty() { &t.app } else { &t.title };
            let font_size = 12. + a * 3.;
            if self.ticker.read(cx).text != *title || self.ticker.read(cx).size != font_size {
                self.ticker.update(cx, |ticker, cx| {
                    if ticker.text != *title {
                        ticker.text = title.clone();
                        ticker.start = Instant::now();
                    }
                    ticker.size = font_size;
                    cx.notify();
                });
            }
            let wave = div().flex_none().mr(px(7.)).w(px(18.)).h(px(15.)).child(
                gpui::AnyView::from(self.wave.clone())
                    .cached(gpui::StyleRefinement::default().size_full()),
            );
            let top = div()
                .window_control_area(gpui::WindowControlArea::Drag)
                .flex()
                .items_center()
                .gap(px(8. + 6. * a))
                .w_full()
                .child(cover)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .overflow_hidden()
                        .child(
                            gpui::AnyView::from(self.ticker.clone()).cached(
                                gpui::StyleRefinement::default()
                                    .w_full()
                                    .h(px(20. + 3. * a))
                                    .flex_none(),
                            ),
                        )
                        .when(a > 0.65, |d| {
                            d.child(
                                div()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .overflow_hidden()
                                    .text_color(rgb(0xaaaab1))
                                    .child(t.artist.clone()),
                            )
                        }),
                )
                .child(wave);
            let mut card = div()
                .id("street-media")
                .absolute()
                .top(px(3.))
                .left(px((f32::from(window.viewport_size().width) - w) / 2.))
                .w(px(w))
                .h(px(h))
                .rounded(px(14.5 + a * 17.5))
                .overflow_hidden()
                .occlude()
                .bg(rgb(0x030304))
                .px(px(5. + 15. * a))
                .pt(px(4. + 14. * a))
                .flex()
                .flex_col()
                .text_color(rgb(0xffffff))
                .text_size(px(12.))
                .on_hover(cx.listener(|player, entered: &bool, _, cx| {
                    if !*entered {
                        player.preview = None;
                    }
                    if player.expanded != *entered {
                        player.from = player.amount;
                        player.start = Instant::now();
                        player.expanded = *entered;
                        cx.notify();
                    }
                }))
                .child(top);
            if a > 0.78 {
                let valid = t.duration > 0. && t.position <= t.duration + 2.;
                let fraction = if valid {
                    (t.position / t.duration).clamp(0., 1.) as f32
                } else {
                    0.
                };
                let fraction = self.preview.unwrap_or(fraction);
                let position = fraction as f64 * t.duration;
                let timeline = div()
                    .mt(px(12.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_color(rgb(0xb4b4ba))
                    .child(if valid { clock(position) } else { "—".into() })
                    .child(
                        div()
                            .id("island-seek")
                            .relative()
                            .w(px(208.))
                            .h(px(20.))
                            .flex()
                            .items_center()
                            .child(super::super::output_view::bounds_tracker(
                                self.seek_bounds.clone(),
                            ))
                            .when(valid && t.seek, |bar| {
                                bar.cursor_pointer()
                                    .on_mouse_down(
                                        gpui::MouseButton::Left,
                                        cx.listener(|p, e: &gpui::MouseDownEvent, _, cx| {
                                            cx.stop_propagation();
                                            p.scrub(e.position.x, false, cx)
                                        }),
                                    )
                                    .on_mouse_move(cx.listener(
                                        |p, e: &gpui::MouseMoveEvent, _, cx| {
                                            if p.preview.is_some() {
                                                p.scrub(e.position.x, false, cx)
                                            }
                                        },
                                    ))
                                    .on_mouse_up(
                                        gpui::MouseButton::Left,
                                        cx.listener(|p, e: &gpui::MouseUpEvent, _, cx| {
                                            if p.preview.is_some() {
                                                p.scrub(e.position.x, true, cx)
                                            }
                                        }),
                                    )
                                    .on_mouse_up_out(
                                        gpui::MouseButton::Left,
                                        cx.listener(|p, e: &gpui::MouseUpEvent, _, cx| {
                                            if p.preview.is_some() {
                                                p.scrub(e.position.x, true, cx)
                                            }
                                        }),
                                    )
                            })
                            .child(
                                div()
                                    .w_full()
                                    .h(px(5.))
                                    .rounded(px(3.))
                                    .bg(rgb(0x38383d))
                                    .child(
                                        div()
                                            .w(px(208. * fraction))
                                            .h_full()
                                            .rounded(px(3.))
                                            .bg(rgb(0xeeeeee)),
                                    ),
                            )
                            .when(valid && t.seek, |bar| {
                                bar.child(
                                    div()
                                        .absolute()
                                        .left(px(198. * fraction))
                                        .top(px(5.))
                                        .size(px(10.))
                                        .rounded(px(5.))
                                        .bg(rgb(0xffffff)),
                                )
                            }),
                    )
                    .child(if valid {
                        format!("−{}", clock(t.duration - position))
                    } else {
                        "—".into()
                    });
                let mut controls = div()
                    .mt(px(8.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(16.));
                for (action, symbol, enabled) in [
                    ("prev", "◀\u{fe0e}◀\u{fe0e}", t.prev),
                    (
                        "toggle",
                        if t.playing { "Ⅱ" } else { "▶\u{fe0e}" },
                        t.toggle,
                    ),
                    ("next", "▶\u{fe0e}▶\u{fe0e}", t.next),
                ] {
                    let commands = self.commands.clone();
                    controls = controls.child(
                        div()
                            .id(action)
                            .size(px(48.))
                            .rounded(px(24.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(if action == "toggle" { 23. } else { 16. }))
                            .opacity(if enabled { 1. } else { 0.3 })
                            .when(enabled, |b| {
                                b.cursor_pointer()
                                    .hover(|b| b.bg(rgba(0xffffff1a)))
                                    .on_click(move |_, _, cx| {
                                        cx.stop_propagation();
                                        let _ = commands.try_send(action.to_owned());
                                    })
                            })
                            .child(symbol),
                    );
                }
                card = card.child(timeline).child(controls);
            }
            card.into_any_element()
        }
    }
}
