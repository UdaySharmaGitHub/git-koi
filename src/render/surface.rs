//! Where a pixel lands on a part's surface, in the coordinates the coat paints in.

use crate::coat::SurfacePoint;

use super::curve::CurveSample;
use super::shading::calculate_dither_threshold;

/// The surface point under a pixel, from the pixel's sample of a part's curve and the
/// length of that curve.
pub(super) fn locate_surface_point(
    curve_sample: &CurveSample,
    length_pixels: f64,
    pixel_position: [u32; 2],
) -> SurfacePoint {
    SurfacePoint {
        along_fraction: curve_sample.along_fraction,
        lateral_fraction: curve_sample.lateral_pixels / curve_sample.half_width_pixels,
        length_pixels,
        half_width_pixels: curve_sample.half_width_pixels,
        dither_threshold: calculate_dither_threshold(pixel_position),
    }
}
