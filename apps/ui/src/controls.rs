//! Hardware-style controls drawn with vector primitives.

use crate::{Align, BoxStyle, Canvas, TextStyle, Theme, View, VuBallistics};
use std::f32::consts::PI;

const KNOB_START: f32 = 0.75 * PI;
const KNOB_SWEEP: f32 = 1.5 * PI;
const LABEL_SIZE: f32 = 11.0;

/// A rotary control showing `value` in `0.0..=1.0`.
pub fn knob<M>(v: &mut View<M>, key: &str, label: &str, value: f32, size: f32, theme: &Theme) {
    let value = value.clamp(0.0, 1.0);
    labelled(v, key, label, (size, size), theme, |c| {
        let center = (size / 2.0, size / 2.0);
        let (track, cap) = (size * 0.42, size * 0.31);
        c.arc(center, track, (KNOB_START, KNOB_SWEEP), 3.0, theme.track_bg);
        if value > 0.0 {
            c.arc(center, track, (KNOB_START, KNOB_SWEEP * value), 3.0, theme.accent);
        }
        c.circle(center, cap, theme.cap_body, Some((theme.cap_rim, 2.0)));
        let (sin, cos) = (KNOB_START + KNOB_SWEEP * value).sin_cos();
        let at = |r: f32| (center.0 + cos * r, center.1 + sin * r);
        c.line(at(cap * 0.25), at(cap * 0.88), 2.5, theme.text_primary);
    });
}

/// A vertical slider showing `value` in `0.0..=1.0`.
pub fn fader<M>(v: &mut View<M>, key: &str, label: &str, value: f32, (w, h): (f32, f32), theme: &Theme) {
    let value = value.clamp(0.0, 1.0);
    labelled(v, key, label, (w, h), theme, |c| {
        let x = w / 2.0;
        let (top, bottom) = (10.0, (h - 10.0).max(11.0));
        let thumb = bottom - value * (bottom - top);
        let half = w * 0.34;
        c.line((x, top), (x, bottom), 4.0, theme.track_bg);
        c.line((x, bottom), (x, thumb), 3.0, theme.accent);
        c.line((x - half, thumb), (x + half, thumb), 10.0, theme.cap_body);
        c.line((x - half * 0.75, thumb), (x + half * 0.75, thumb), 2.0, theme.text_primary);
    });
}

/// A segmented level meter with a held peak.
pub fn vu_meter<M>(v: &mut View<M>, key: &str, label: &str, vu: VuBallistics, (w, h): (f32, f32), theme: &Theme) {
    const SEGMENTS: u8 = 12;
    labelled(v, key, label, (w, h), theme, |c| {
        let step = (h - 8.0).max(12.0) / f32::from(SEGMENTS);
        for i in 0..SEGMENTS {
            let level = f32::from(i + 1) / f32::from(SEGMENTS);
            let lit = vu.level >= level * 0.95;
            let peak = (vu.peak_hold - level).abs() <= 0.5 / f32::from(SEGMENTS);
            let color = if !lit && !peak {
                theme.track_bg
            } else if level > 0.85 {
                theme.meter_red
            } else if level > 0.65 {
                theme.meter_amber
            } else {
                theme.meter_green
            };
            let y = h - 4.0 - (f32::from(i) + 0.5) * step;
            c.line((4.0, y), ((w - 4.0).max(5.0), y), step * 0.65, color);
        }
    });
}

/// An indicator lamp with its label to the right.
pub fn led<M>(v: &mut View<M>, key: &str, label: &str, on: bool, theme: &Theme) {
    let style = BoxStyle { align: Align::Center, gap: 6.0, ..Default::default() };
    v.row(key, style, |v| {
        v.canvas("lamp", (14.0, 14.0), |c| {
            let fill = if on { theme.led_on } else { theme.led_off };
            c.circle((7.0, 7.0), 5.0, fill, Some((theme.border, 1.5)));
        });
        v.text("label", label, TextStyle { color: theme.text_muted, size: LABEL_SIZE });
    });
}

fn labelled<M>(
    v: &mut View<M>,
    key: &str,
    label: &str,
    size: (f32, f32),
    theme: &Theme,
    draw: impl FnOnce(&mut Canvas),
) {
    let style = BoxStyle { align: Align::Center, gap: 4.0, ..Default::default() };
    v.col(key, style, |v| {
        v.canvas("canvas", size, draw);
        v.text("label", label, TextStyle { color: theme.text_muted, size: LABEL_SIZE });
    });
}
