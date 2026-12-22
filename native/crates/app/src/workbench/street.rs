//! Local Windows dark shell. The same decoded texture is reused for every panel.
use super::Workbench;
use gpui::{
    AnyElement, Bounds, Context, IntoElement, Pixels, RenderImage, Styled, Window, canvas, point,
    px, size,
};
use std::sync::Arc;

#[derive(Default)]
pub(super) struct Street {
    started: bool,
    choosing: bool,
    image: Option<(Arc<RenderImage>, f32, f32)>,
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
    Bounds::new(point(px(x), px(y)), size(px(w), px(h)))
}

// The player's bowl profile: 9.5 logical pixels of bezel, 23 pixels of depth.
fn shift(distance: f32) -> f32 {
    23. * (1. - distance / 9.5).clamp(0., 1.).powi(2)
}

type Wallpaper = (Arc<RenderImage>, f32, f32);

fn custom_path() -> anyhow::Result<std::path::PathBuf> {
    Ok(std::env::current_exe()?
        .with_file_name("data")
        .join("user-data")
        .join("wallpaper.png"))
}

fn decode_wallpaper(path: &std::path::Path, save: bool) -> anyhow::Result<Wallpaper> {
    let reader = image::ImageReader::open(path)?.with_guessed_format()?;
    let (w, h) = reader.into_dimensions()?;
    anyhow::ensure!(
        w > 0 && h > 0 && u64::from(w) * u64::from(h) <= 64_000_000,
        "Допустимый размер до 64 Мп"
    );
    let img = image::ImageReader::open(path)?
        .with_guessed_format()?
        .decode()?;
    let mut bitmap = if w.max(h) > 5120 {
        img.thumbnail(5120, 5120)
    } else {
        img
    }
    .into_rgba8();
    if save {
        let target = custom_path()?;
        std::fs::create_dir_all(target.parent().unwrap())?;
        let temp = target.with_extension(format!("{}.tmp", std::process::id()));
        let result = bitmap
            .save_with_format(&temp, image::ImageFormat::Png)
            .map_err(anyhow::Error::from)
            .and_then(|_| Ok(std::fs::rename(&temp, &target)?));
        if result.is_err() {
            let _ = std::fs::remove_file(temp);
        }
        result?;
    }
    let (w, h) = bitmap.dimensions();
    for p in bitmap.pixels_mut() {
        p.0.swap(0, 2);
    }
    Ok((
        Arc::new(RenderImage::new([image::Frame::new(bitmap)])),
        w as f32,
        h as f32,
    ))
}

impl Workbench {
    pub(super) fn choose_wallpaper(&mut self, cx: &mut Context<Self>) {
        if self.street.choosing {
            return;
        }
        self.street.choosing = true;
        let picker = self.show_open_dialog(
            crate::file_dialog::FileDialog {
                files: true,
                title: Some("Выберите обои".into()),
                button_label: Some("Установить".into()),
                filters: vec![(
                    "Изображения".into(),
                    vec!["png".into(), "jpg".into(), "jpeg".into()],
                )],
                ..Default::default()
            },
            cx,
        );
        cx.spawn(async move |wb, cx| {
            let path = picker.await.unwrap_or_default().into_iter().next();
            let result = match path {
                None => None,
                Some(path) => Some(
                    cx.background_executor()
                        .spawn(async move { decode_wallpaper(&path, true) })
                        .await,
                ),
            };
            let _ = wb.update(cx, |wb, cx| {
                wb.street.choosing = false;
                match result {
                    Some(Ok(image)) => wb.street.image = Some(image),
                    Some(Err(e)) => wb.notify_error(format!("Не удалось установить обои. {e}")),
                    None => return,
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn glass(&self) -> bool {
        cfg!(all(windows, not(test)))
            && self.theme.kind == crate::theme::ThemeKind::Dark
            && self.street.image.is_some()
    }
    pub(super) fn load_street(&mut self, cx: &mut Context<Self>) {
        if !cfg!(all(windows, not(test))) || self.street.started {
            return;
        }
        self.street.started = true;
        let job = cx.background_executor().spawn(async {
            let path = custom_path().ok()?;
            decode_wallpaper(&path, false).ok().or_else(|| {
                decode_wallpaper(
                    &std::env::current_exe()
                        .ok()?
                        .with_file_name("street-local.png"),
                    false,
                )
                .ok()
            })
        });
        cx.spawn(async move |this, cx| {
            let loaded = job.await;
            let _ = this.update(cx, |workbench, cx| {
                if workbench.street.image.is_none() {
                    workbench.street.image = loaded;
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn street_layer(&self, panel: Option<[f32; 4]>) -> Option<AnyElement> {
        if !self.glass() {
            return None;
        }
        let (image, iw, ih) = self.street.image.clone()?;
        let layer = canvas(
            |_, _, _| (),
            move |bounds, _, window: &mut Window, _| {
                let viewport = window.viewport_size();
                let (w, h) = (f32::from(viewport.width), f32::from(viewport.height));
                let scale = (w / iw).max(h / ih);
                let mut paint = |clip, dx: f32, dy: f32| {
                    let frame = rect(
                        (w - iw * scale) * 0.5 + dx,
                        (h - ih * scale) * 0.5 + dy,
                        iw * scale,
                        ih * scale,
                    );
                    let _ = window.paint_image(
                        clip,
                        frame,
                        Default::default(),
                        image.clone(),
                        0,
                        false,
                    );
                };
                if panel.is_none() {
                    paint(bounds, 0., 0.);
                    return;
                }
                let x = f32::from(bounds.left());
                let y = f32::from(bounds.top());
                let a = f32::from(bounds.size.width);
                let b = f32::from(bounds.size.height);
                let r = 22_f32.min(a / 2.).min(b / 2.);
                if r < 10. {
                    return;
                }
                // Four bands cover the same edge with fewer sprite submissions.
                for (offset, thickness) in [(0., 1.), (1., 2.), (3., 3.), (6., 4.)] {
                    let t = offset;
                    let d = shift(t + thickness * 0.5);
                    paint(rect(x + t, y + r, thickness, b - 2. * r), -d, 0.);
                    paint(
                        rect(x + a - t - thickness, y + r, thickness, b - 2. * r),
                        d,
                        0.,
                    );
                    paint(rect(x + r, y + t, a - 2. * r, thickness), 0., -d);
                    paint(
                        rect(x + r, y + b - t - thickness, a - 2. * r, thickness),
                        0.,
                        d,
                    );
                }
            },
        )
        .absolute();
        Some(
            match panel {
                None => layer.inset_0().size_full(),
                Some([x, y, w, h]) => layer
                    .left(px(x))
                    .top(px(y))
                    .w(px(w.max(0.)))
                    .h(px(h.max(0.))),
            }
            .into_any_element(),
        )
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn bowl_profile() {
        assert_eq!(super::shift(0.), 23.);
        assert_eq!(super::shift(4.75), 5.75);
        assert_eq!(super::shift(9.5), 0.);
        assert_eq!(super::shift(20.), 0.);
    }
}
