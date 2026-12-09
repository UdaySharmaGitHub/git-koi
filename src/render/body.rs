//! The body: its spine curve, half width, lighting, and shading.

use std::f64::consts::{PI, TAU};

use crate::coat::{KoiCoat, Print};
use crate::motion::{Course, SwimPose};
use crate::pond::Lap;

use super::anatomy::KoiAnatomy;
use super::curve::{CurvePoint, CurveSample, calculate_forward_direction, sample_curve};
use super::head::{calculate_gill_shadow, calculate_head_width_fraction};
use super::shading::{adjust_saturation, choose_shade};
use super::surface::locate_surface_point;

/// The spine follows the pose's course: the still pose's fixed heading and gentle bend,
/// turned by any heading offset, or the pond's lap.
///
/// # Panics
///
/// If the pose laps and no lap is given.
pub(super) fn build_spine(
    koi_anatomy: &KoiAnatomy,
    swim_pose: &SwimPose,
    lap: Option<&Lap>,
) -> Vec<CurvePoint> {
    const HEADING_RADIANS: f64 = -0.08;
    const BEND_RADIANS: f64 = 0.35;
    const WAVE_AMPLITUDE_FRACTION: f64 = 0.06;
    const WAVE_CYCLES: f64 = 0.9;
    let body_length_pixels = koi_anatomy.body_length_pixels;
    let point_count = body_length_pixels.round() as usize;
    const MIN_HALF_WIDTH_PIXELS: f64 = 1.3;
    let calculate_point_half_width = |point_index: usize| {
        calculate_body_half_width(point_index as f64 / point_count as f64, koi_anatomy)
            .max(MIN_HALF_WIDTH_PIXELS)
    };
    let center_points = match swim_pose.course {
        Course::Hover {
            heading_offset_radians,
            ..
        } => {
            let mut center_points = vec![CurvePoint {
                position: [0.0, 0.0],
                half_width_pixels: calculate_point_half_width(0),
            }];
            for point_index in 1..point_count {
                let backward_angle_radians = HEADING_RADIANS
                    + heading_offset_radians
                    + PI
                    + BEND_RADIANS * point_index as f64 / point_count as f64;
                let [previous_x, previous_y] = center_points[point_index - 1].position;
                center_points.push(CurvePoint {
                    position: [
                        previous_x + backward_angle_radians.cos(),
                        previous_y + backward_angle_radians.sin(),
                    ],
                    half_width_pixels: calculate_point_half_width(point_index),
                });
            }
            center_points
        }
        // Each body point sits one pixel of lap behind the one in front.
        Course::Lap { angle_radians } => {
            let lap = lap.expect("a lapping pose swims a lap");
            (0..point_count)
                .map(|point_index| CurvePoint {
                    position: lap.position_behind(angle_radians, point_index as f64),
                    half_width_pixels: calculate_point_half_width(point_index),
                })
                .collect()
        }
    };
    let mut body_spine = Vec::with_capacity(point_count);
    for (point_index, center_point) in center_points.iter().enumerate() {
        let along_fraction = point_index as f64 / point_count as f64;
        let forward_direction = calculate_forward_direction(&center_points, point_index);
        let head_wave_fraction = 0.1;
        let wave_envelope =
            head_wave_fraction + (1.0 - head_wave_fraction) * along_fraction.powi(2);
        let wave_offset = body_length_pixels
            * WAVE_AMPLITUDE_FRACTION
            * swim_pose.wave_strength
            * wave_envelope
            * (along_fraction * TAU * WAVE_CYCLES - swim_pose.wave_phase_radians).sin();
        body_spine.push(CurvePoint {
            position: [
                center_point.position[0] - forward_direction[1] * wave_offset,
                center_point.position[1] + forward_direction[0] * wave_offset,
            ],
            half_width_pixels: center_point.half_width_pixels,
        });
    }
    body_spine
}

/// The spine's inner rim, drawn in the darkest shade of its paint.
pub(super) fn is_on_spine_rim(spine_sample: &CurveSample) -> bool {
    const INNER_RIM_PIXELS: f64 = 0.8;
    spine_sample.distance_pixels > spine_sample.half_width_pixels - INNER_RIM_PIXELS
}

/// The spine's surface, which the head and body share, so patches cross from one to
/// the other. It shows the patches over the ground, the glints on the patches, and a
/// highlight where the ground has sheen.
pub(super) fn shade_body(
    body_spine: &[CurvePoint],
    sample_position: [f64; 2],
    pixel_position: [u32; 2],
    koi_anatomy: &KoiAnatomy,
    koi_coat: &KoiCoat,
) -> Option<[u8; 4]> {
    let body_sample = &sample_curve(body_spine, sample_position)?;
    let surface_point =
        locate_surface_point(body_sample, koi_anatomy.body_length_pixels, pixel_position);
    let patch_paint = koi_coat.paint(Print::Patches, &surface_point);
    let is_on_patch = patch_paint.is_some();
    let body_paint = patch_paint
        .or_else(|| koi_coat.paint(Print::Ground, &surface_point))
        .expect("the ground covers every point");
    if is_on_spine_rim(body_sample) {
        return Some(body_paint.shade_ramp[0]);
    }
    if is_on_patch && let Some(glint_paint) = koi_coat.paint(Print::Glints, &surface_point) {
        return Some(glint_paint.shade_ramp[0]);
    }
    let lateral_fraction = surface_point.lateral_fraction;
    let sheen_highlight = calculate_sheen_highlight(body_sample.along_fraction, lateral_fraction);
    let surface_brightness = calculate_body_brightness(body_sample, lateral_fraction, koi_anatomy)
        + (body_paint.brightness_shift + body_paint.sheen * sheen_highlight);
    Some(adjust_saturation(
        choose_shade(body_paint.shade_ramp, surface_brightness, pixel_position),
        body_paint.saturation,
    ))
}

/// Where sheen catches the light: a soft glow along the back and a bright band behind
/// the head.
fn calculate_sheen_highlight(along_fraction: f64, lateral_fraction: f64) -> f64 {
    const BACK_GLOW: f64 = 0.1;
    const BAND_ALONG_FRACTION: f64 = 0.35;
    const BAND_HALF_WIDTH_FRACTION: f64 = 0.06;
    const BAND_BRIGHTNESS: f64 = 0.3;
    let band_brightness = if (along_fraction - BAND_ALONG_FRACTION).abs() < BAND_HALF_WIDTH_FRACTION
    {
        BAND_BRIGHTNESS
    } else {
        0.0
    };
    BACK_GLOW * (1.0 - lateral_fraction.abs()) + band_brightness
}

fn calculate_body_brightness(
    body_sample: &CurveSample,
    lateral_fraction: f64,
    koi_anatomy: &KoiAnatomy,
) -> f64 {
    const AMBIENT_BRIGHTNESS: f64 = 0.24;
    const DIFFUSE_STRENGTH: f64 = 0.7;
    const LIGHT_DIRECTION: [f64; 3] = [-0.32, -0.5, 0.8];
    let surface_normal_z = (1.0 - lateral_fraction.powi(2)).max(0.0).sqrt();
    let incident_light = lateral_fraction
        * (body_sample.normal_direction[0] * LIGHT_DIRECTION[0]
            + body_sample.normal_direction[1] * LIGHT_DIRECTION[1])
        + surface_normal_z * LIGHT_DIRECTION[2];
    let mut surface_brightness = AMBIENT_BRIGHTNESS + DIFFUSE_STRENGTH * incident_light.max(0.0);
    let dorsal_span = 0.27..0.62;
    let dorsal_half_width_fraction = 0.1;
    let dorsal_shadow = 0.18;
    if dorsal_span.contains(&body_sample.along_fraction)
        && lateral_fraction.abs() < dorsal_half_width_fraction
    {
        surface_brightness -= dorsal_shadow;
    }
    surface_brightness -=
        calculate_gill_shadow(body_sample.along_fraction, lateral_fraction, koi_anatomy);
    surface_brightness
}

/// The spine is drawn as a chain of round segments. The head gives the front of its
/// width. Behind the head, the body keeps its full width to the shoulders, then tapers
/// to the tail stalk.
pub(super) fn calculate_body_half_width(along_fraction: f64, koi_anatomy: &KoiAnatomy) -> f64 {
    const MIN_SHOULDER_FRACTION: f64 = 0.3;
    const SHOULDER_GAP_FRACTION: f64 = 0.04;
    const TAPER_END_FRACTION: f64 = 0.92;
    const TAIL_WIDTH_FRACTION: f64 = 0.26;
    let head_slant_fraction = koi_anatomy.head_slant_fraction;
    let width_fraction = if along_fraction < head_slant_fraction {
        calculate_head_width_fraction(along_fraction, koi_anatomy)
    } else {
        let shoulder_fraction =
            (head_slant_fraction + SHOULDER_GAP_FRACTION).max(MIN_SHOULDER_FRACTION);
        let taper_length_fraction = TAPER_END_FRACTION - shoulder_fraction;
        (1.0 - ((along_fraction - shoulder_fraction).max(0.0) / taper_length_fraction)
            .powf(koi_anatomy.tail_taper_exponent))
        .max(TAIL_WIDTH_FRACTION)
    };
    koi_anatomy.body_width_pixels / 2.0 * width_fraction
}
