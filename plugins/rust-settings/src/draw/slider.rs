//! Slider geometry is shared by drawing, pointer input and keyboard adjustments.

use super::*;

/// Volume and brightness share a track, a fixed percentage column and an optional app icon.
pub(super) unsafe fn paint_slider(mem: HDC, ink: &mut Ink, t: &Theme, cw: i32, a: &App, inner: RECT, i: usize, label: &str, dial: Dial, icon: &Option<(String, i32)>) {
    use values::{Value, value};
    let dpi = a.dpi;
    let p = |v: i32| v * dpi / 96;
    unsafe {
        let (l, rt) = track(cw, dpi);
        let mut lab = RECT { right: l - p(24), ..inner };
        if icon.is_some() {
            // an app's icon on the left, like the Apps and Windows' own volume lists
            let sz = p(24);
            DrawIconEx(mem, lab.left, (inner.top + inner.bottom - sz) / 2, cache::program_icon(icon, sz), sz, sz, 0, null_mut(), DI_NORMAL);
            lab.left += sz + p(12);
        }
        let v = match value(i, || Value::Level(dial.level())) {
            Value::Level(v) => v,
            _ => None,
        };
        let dragging = a.drag.as_ref().is_some_and(|d| d.dial == dial);
        ink.body(type_scale::BODY, label, lab, if v.is_some() { t.fg } else { t.dim }, DT_LEFT);
        glass::with_canvas(mem, |g| glass::slider(g, l, rt, (inner.top + inner.bottom) / 2, v, t, dpi, a.hover == Some(i), dragging));
        ink.body(type_scale::BODY, &percent_text(v), RECT { left: rt + p(14), ..inner }, if dragging { t.accent } else { t.fg }, DT_RIGHT);
    }
}

/// Left and right end of a row's slider for a client width `cw`.
pub(crate) fn track(cw: i32, dpi: i32) -> (i32, i32) {
    let p = |v: i32| v * dpi / 96;
    let (l, r) = col(cw, dpi);
    let end = r - p(control::SLIDER_END);
    (end - p(control::SLIDER_MAX).min((r - l) / 2 - p(62)), end)
}

/// The volume (0..=1) a click or drag at `x` means.
pub(crate) fn slider_value(x: i32, l: i32, r: i32) -> f32 {
    (((x - l) as f32 / (r - l).max(1) as f32).clamp(0.0, 1.0) * 100.0).round() / 100.0
}
impl Drag {
    // Keep the exact point grabbed on the thumb. Pressing the track seeks immediately.
    pub(crate) fn start(dial: Dial, l: i32, r: i32, x: i32, v: f32, dpi: i32) -> Self {
        let centre = l + ((r - l) as f32 * v).round() as i32;
        let grab = (x - centre).abs() <= control::THUMB_RADIUS * dpi / 96;
        Self { dial, l, r, offset: if grab { x - centre } else { 0 }, last: if grab { v } else { slider_value(x, l, r) } }
    }

    pub(crate) fn adjust(&mut self, x: i32) -> Option<(Dial, f32)> {
        let v = slider_value(x - self.offset, self.l, self.r);
        if (v - self.last).abs() < 0.005 { return None; }
        self.last = v;
        Some((self.dial, v))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grabbing_the_thumb_does_not_seek_and_dragging_clamps() {
        let mut d = Drag::start(Dial::Bright, 100, 300, 209, 0.5, 96);
        assert_eq!(d.adjust(209), None);
        assert_eq!(d.adjust(229), Some((Dial::Bright, 0.6)));
        assert_eq!(d.adjust(900), Some((Dial::Bright, 1.0)));
        assert_eq!(d.adjust(-100), Some((Dial::Bright, 0.0)));
        assert_eq!(Drag::start(Dial::Bright, 100, 300, 250, 0.2, 96).last, 0.75);
    }

    #[test]
    fn percentage_and_track_leave_space_for_an_app_icon_and_name() {
        for dpi in [96, 120, 144, 192] {
            let p = |x: i32| x * dpi / 96;
            for cw in [680, 1010, 1920].map(p) {
                let (left, right) = col(cw, dpi);
                let (start, end) = track(cw, dpi);
                assert!(start - p(24) >= left + p(18 + 24 + 12 + 84));
                assert!(end + p(14 + 42 + 18) <= right && end - start >= p(120));
            }
        }
    }
}
