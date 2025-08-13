// helpers to write images in ASCII PPM (P3) format.
use std::{fs::File, io::Write};

use crate::tracer::color::{Color, color_to_ppm_string};

// Create (or truncate) a PPM file and write the required PPM file header.
pub fn create_ppm_file(path: &str, width: i32, height: i32) -> std::io::Result<File> {
    let mut file = File::create(path)?; // open the file
    file.write(format!("P3\n{} {}\n255\n", width, height).as_bytes())?; // write the image header

    // Return the open `File` so you can append pixel rows
    return Ok(file);
}

// Convert a floating-point color to "R G B\n" text and append it to the file.
pub fn write_color_to_file(file: &mut File, color: &Color, brightness: f64) {
    // Scale the color by brightness, convert to a PPM-friendly string like "128 64 255\n",
    // then write it to the file as bytes.
    let res = file.write(color_to_ppm_string(&(color.clone() * brightness)).as_bytes());
    if res.is_err() {
        eprintln!("Error writing to file: {}", res.unwrap_err());
    }
}
