//! The head: the front of the spine's width, rising from a round nose along its slant,
//! and the gill line near the slant's end. It shares the spine's surface with the body.

use std::f64::consts::PI;

use super::anatomy::KoiAnatomy;

/// The head's width as a share of the body width, up to the end of its slant. It
/// widens from a round nose along a gentle slant, so no segment outgrows the one in
/// front of it: a steeper rise leaves a knob at the tip, and a narrow head behind a
/// wide body leaves a pinch.
pub(super) fn calculate_head_width_fraction(along_fraction: f64, koi_anatomy: &KoiAnatomy) -> f64 {
    let nose_width_fraction = koi_anatomy.nose_width_fraction;
    nose_width_fraction
        + (1.0 - nose_width_fraction)
            * (along_fraction / koi_anatomy.head_slant_fraction * PI / 2.0).sin()
}

/// The gill line's shadow across the sides of the spine, near the back of the head's
/// slant, and zero elsewhere.
pub(super) fn calculate_gill_shadow(
    along_fraction: f64,
    lateral_fraction: f64,
    koi_anatomy: &KoiAnatomy,
) -> f64 {
    const GILL_SLANT_FRACTION: f64 = 0.72;
    const GILL_HALF_THICKNESS_PIXELS: f64 = 0.5;
    const GILL_INNER_FRACTION: f64 = 0.3;
    const GILL_SHADOW: f64 = 0.22;
    let gill_along_fraction = koi_anatomy.head_slant_fraction * GILL_SLANT_FRACTION;
    if ((along_fraction - gill_along_fraction) * koi_anatomy.body_length_pixels).abs()
        < GILL_HALF_THICKNESS_PIXELS
        && lateral_fraction.abs() > GILL_INNER_FRACTION
    {
        GILL_SHADOW
    } else {
        0.0
    }
}
