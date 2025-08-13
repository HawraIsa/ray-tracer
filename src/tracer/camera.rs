use crate::tracer::{point::Point, ray::Ray};

pub struct Camera {
    origin: Point,
    corner: Point,
    horizontal: Point,
    vertical: Point,
}

impl Camera {
    // focal length can control the FOV of the camera, higher values zoom in and lower ones zoom out
    pub fn new(origin: Point, aspect_ratio: f64, focal_length: f64) -> Camera {
        let height = 2.0;
        let width = aspect_ratio * height;
        let hori = Point {
            x: width,
            y: 0.0,
            z: 0.0,
        }; // horizontal line
        let vert = Point {
            x: 0.0,
            y: height,
            z: 0.0,
        }; // vertical line

        return Camera {
            origin: origin,
            corner: origin
                - hori / 2.0
                - vert / 2.0
                - Point {
                    x: 0.0,
                    y: 0.0,
                    z: focal_length,
                },
            horizontal: hori,
            vertical: vert,
        };
    }

    // get the ray for the coordinates provided
    pub fn get_ray(&self, u: f64, v: f64) -> Ray {
        return Ray::new(
            self.origin,
            self.corner + u * self.horizontal + v * self.vertical - self.origin,
        );
    }
}
