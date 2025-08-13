use crate::tracer::point::Point;

pub type Color = Point;

pub fn color_to_ppm_string(color: &Color) -> String {
    return format!(
        "{} {} {}\n",
        convert_to_256(color.x),
        convert_to_256(color.y),
        convert_to_256(color.z),
    ); // format the color for the ppm format
}

// convert from float between 0.0 and 1.0 to int from between 0 and 256
fn convert_to_256(val: f64) -> i32 {
    return ((256.0 * (val.clamp(0.0, 1.0))) as i32).clamp(0, 256);
}