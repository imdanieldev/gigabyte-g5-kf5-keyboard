//! Pure, host-rendered lighting effects.
//!
//! The firmware animation commands are not consistent across Insyde revisions.
//! These functions instead produce color frames which can be sent through the
//! same DCHU color channel used by static colors.

use crate::keyboard::{EffectKind, Rgb};

const AURORA: [Rgb; 4] = [
    Rgb::new(0, 255, 130),
    Rgb::new(0, 210, 255),
    Rgb::new(110, 60, 255),
    Rgb::new(0, 255, 195),
];
const OCEAN: [Rgb; 4] = [
    Rgb::new(0, 50, 255),
    Rgb::new(0, 175, 255),
    Rgb::new(0, 255, 190),
    Rgb::new(15, 90, 240),
];

/// Return left/center/right colors for one animation frame.
///
/// `single_zone` is important for KB type 6/22: all three protocol channels
/// address the same physical backlight, so every frame must be uniform there.
pub fn frame(
    effect: EffectKind,
    elapsed_seconds: f32,
    speed: f32,
    base: [Rgb; 3],
    single_zone: bool,
) -> [Rgb; 3] {
    let t = elapsed_seconds.max(0.0);
    let speed = speed.clamp(0.05, 10.0);
    let base = if single_zone { [base[0]; 3] } else { base };

    match effect {
        EffectKind::Custom | EffectKind::All => base,
        EffectKind::Smooth => rainbow(t * 0.055 * speed, 0.88, 1.0, 0.07, single_zone),
        EffectKind::Breath => {
            let pulse = 0.12 + 0.88 * (0.5 - 0.5 * (t * 2.2 * speed).cos());
            scale_colors(base, pulse)
        }
        EffectKind::Random => {
            let step = (t * 1.5 * speed).floor() as u32;
            let colors = [
                random_color(step),
                random_color(step.wrapping_add(1)),
                random_color(step.wrapping_add(2)),
            ];
            if single_zone {
                [colors[0]; 3]
            } else {
                colors
            }
        }
        EffectKind::Wave => rainbow(t * 0.08 * speed, 0.9, 1.0, 0.16, single_zone),
        EffectKind::Dance => {
            let hue = (t * 0.11 * speed + 0.08 * (t * 3.0 * speed).sin()).rem_euclid(1.0);
            let value = 0.65 + 0.35 * (t * 4.0 * speed).sin().abs();
            rainbow(hue, 0.9, value, 0.12, single_zone)
        }
        EffectKind::Tempo => {
            let pulse = 0.25 + 0.75 * (0.5 - 0.5 * (t * 5.0 * speed).cos());
            let color = hsv_to_rgb((t * 0.09 * speed).rem_euclid(1.0), 0.9, pulse);
            if single_zone {
                [color; 3]
            } else {
                [
                    color,
                    hsv_to_rgb((t * 0.09 * speed + 0.12).rem_euclid(1.0), 0.9, pulse),
                    hsv_to_rgb((t * 0.09 * speed + 0.24).rem_euclid(1.0), 0.9, pulse),
                ]
            }
        }
        EffectKind::Flash => {
            let on = (t * 3.0 * speed).rem_euclid(1.0) < 0.5;
            if on {
                base
            } else {
                [Rgb::BLACK; 3]
            }
        }
        EffectKind::Aurora => palette_frame(&AURORA, t * 0.10 * speed, 0.09, single_zone),
        EffectKind::Ocean => palette_frame(&OCEAN, t * 0.12 * speed, 0.11, single_zone),
        EffectKind::Pulse => {
            let cycle = (t * 0.8 * speed).rem_euclid(1.0);
            let intensity = 0.08 + 0.92 * (-5.0 * cycle).exp();
            scale_colors(base, intensity)
        }
    }
}

fn rainbow(hue: f32, saturation: f32, value: f32, phase: f32, single_zone: bool) -> [Rgb; 3] {
    let colors = [
        hsv_to_rgb(hue, saturation, value),
        hsv_to_rgb(hue + phase, saturation, value),
        hsv_to_rgb(hue + phase * 2.0, saturation, value),
    ];
    if single_zone {
        [colors[0]; 3]
    } else {
        colors
    }
}

fn palette_frame(palette: &[Rgb], position: f32, phase: f32, single_zone: bool) -> [Rgb; 3] {
    let colors = [
        sample_palette(palette, position),
        sample_palette(palette, position + phase),
        sample_palette(palette, position + phase * 2.0),
    ];
    if single_zone {
        [colors[0]; 3]
    } else {
        colors
    }
}

fn sample_palette(palette: &[Rgb], position: f32) -> Rgb {
    if palette.is_empty() {
        return Rgb::BLACK;
    }
    if palette.len() == 1 {
        return palette[0];
    }
    let position = position.rem_euclid(1.0) * palette.len() as f32;
    let index = position.floor() as usize % palette.len();
    let next = (index + 1) % palette.len();
    lerp_color(palette[index], palette[next], position.fract())
}

fn lerp_color(start: Rgb, end: Rgb, amount: f32) -> Rgb {
    let amount = amount.clamp(0.0, 1.0);
    Rgb::new(
        lerp_channel(start.r, end.r, amount),
        lerp_channel(start.g, end.g, amount),
        lerp_channel(start.b, end.b, amount),
    )
}

fn lerp_channel(start: u8, end: u8, amount: f32) -> u8 {
    let start = start as f32;
    let end = end as f32;
    (start + (end - start) * amount).round().clamp(0.0, 255.0) as u8
}

fn scale_colors(colors: [Rgb; 3], scale: f32) -> [Rgb; 3] {
    let scale = scale.clamp(0.0, 1.0);
    colors.map(|color| {
        Rgb::new(
            (color.r as f32 * scale).round().clamp(0.0, 255.0) as u8,
            (color.g as f32 * scale).round().clamp(0.0, 255.0) as u8,
            (color.b as f32 * scale).round().clamp(0.0, 255.0) as u8,
        )
    })
}

fn random_color(step: u32) -> Rgb {
    let mut value = step.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    value ^= value >> 16;
    value = value.wrapping_mul(2_246_822_519);
    value ^= value >> 13;
    Rgb::new(
        (value & 0xff) as u8,
        ((value >> 8) & 0xff) as u8,
        ((value >> 16) & 0xff) as u8,
    )
}

fn hsv_to_rgb(hue: f32, saturation: f32, value: f32) -> Rgb {
    let saturation = saturation.clamp(0.0, 1.0);
    let value = value.clamp(0.0, 1.0);
    let hue = hue.rem_euclid(1.0) * 6.0;
    let sector = hue.floor() as i32;
    let fraction = hue - sector as f32;
    let p = value * (1.0 - saturation);
    let q = value * (1.0 - saturation * fraction);
    let t = value * (1.0 - saturation * (1.0 - fraction));
    let (r, g, b) = match sector.rem_euclid(6) {
        0 => (value, t, p),
        1 => (q, value, p),
        2 => (p, value, t),
        3 => (p, q, value),
        4 => (t, p, value),
        _ => (value, p, q),
    };
    Rgb::new(to_u8(r), to_u8(g), to_u8(b))
}

fn to_u8(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smooth_effect_changes_and_is_uniform_on_one_zone() {
        let base = [Rgb::WHITE; 3];
        let first = frame(EffectKind::Smooth, 0.0, 1.0, base, true);
        let later = frame(EffectKind::Smooth, 2.0, 1.0, base, true);
        assert_eq!(first[0], first[1]);
        assert_eq!(first[1], first[2]);
        assert_eq!(later[0], later[1]);
        assert_eq!(later[1], later[2]);
        assert_ne!(first, later);
    }

    #[test]
    fn multi_zone_wave_has_phase_offsets() {
        let base = [Rgb::WHITE; 3];
        let colors = frame(EffectKind::Wave, 1.0, 1.0, base, false);
        assert_ne!(colors[0], colors[1]);
        assert_ne!(colors[1], colors[2]);
    }

    #[test]
    fn breathing_preserves_white_and_scales_it() {
        let colors = frame(EffectKind::Breath, 0.0, 1.0, [Rgb::WHITE; 3], true);
        assert!(colors[0].r < 255);
        assert_eq!(colors[0].r, colors[0].g);
        assert_eq!(colors[0].g, colors[0].b);
    }

    #[test]
    fn every_effect_is_uniform_on_one_zone() {
        for effect in EffectKind::ALL {
            for elapsed in [0.0, 0.1, 1.0, 10.0] {
                let colors = frame(
                    effect,
                    elapsed,
                    1.3,
                    [Rgb::new(255, 250, 254), Rgb::BLACK, Rgb::BLACK],
                    true,
                );
                assert_eq!(colors[0], colors[1], "{effect:?} at {elapsed}");
                assert_eq!(colors[1], colors[2], "{effect:?} at {elapsed}");
            }
        }
    }

    #[test]
    fn palette_effect_animates() {
        let first = frame(EffectKind::Aurora, 0.0, 1.0, [Rgb::WHITE; 3], false);
        let later = frame(EffectKind::Aurora, 3.0, 1.0, [Rgb::WHITE; 3], false);
        assert_ne!(first, later);
    }
}
