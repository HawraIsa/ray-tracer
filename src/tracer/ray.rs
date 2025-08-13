use crate::tracer::{
    color::Color,
    hit::{HitRecord, Hittable},
    point::Point,
    shape::{Reflect_type},
};

#[derive(Default)]
pub struct Ray {
    pub origin: Point,
    pub direction: Point,
}

const SUN_COLOR: Color = Color {
    x: 1.0,
    y: 1.0,
    z: 0.8,
};
const SKY_COLOR: Color = Color {
    x: 0.8,
    y: 0.8,
    z: 1.0,
}; // used for the background
const BLACK: Color = Color {
    x: 0.0,
    y: 0.0,
    z: 0.0,
};

const SUN_DIRECTION: Point =  Point { x: 1000.0, y: 1000.0, z: 1000.0 };

// get the color of the ray based on the object it had hit
pub fn ray_color(ray: &Ray, world: &dyn Hittable, bounces: i32) -> Color {
    if bounces <= 0 {
        // println!("hit max bounces: {bounces}");
        return BLACK; // return black for shadows
    }
    let mut rec = HitRecord::new();
    if world.hit(ray, 0.001, f64::INFINITY, &mut rec) {
        // calculate a color from the hit point, this gives both shadows and global illumination

        if rec.reflect_type == Reflect_type::Reflect {
            return (rec.color * 0.5) + ( 0.5 * ray_color(&Ray { origin: rec.point, direction: rec.normal }, world, bounces - 1));
        } else if rec.reflect_type == Reflect_type::Diffuse {
            // calculate shadows
            let mut rec_sun = HitRecord::new();
            let mut shadow_bias = 1.0;

            for _ in 0..10 {
                if world.hit(&Ray { origin: rec.point, direction: SUN_DIRECTION.normalize() + Point::random_in_unit_sphere().normalize() / 2.0 }, 0.001, f64::INFINITY, &mut rec_sun) {
                    // return 0.5 * ray_color(&Ray { origin: rec_sun.point, direction: rec_sun.normal + Point::random_in_unit_sphere().unit_vector() }, world, bounces - 1);
                    shadow_bias -= 0.05;
                }
            }

			return rec.color * shadow_bias;
		}

        // diffuse colors
        // let direction = rec.normal + (Point::random_in_unit_sphere().unit_vector()) / 3.0;
        // return (rec.color * 0.4)
        //     + (0.3
        //         * ray_color(
        //             &Ray {
        //                 origin: rec.point,
        //                 direction: rec.normal,
        //             },
        //             world,
        //             bounces - 1,
        //         ))
        //     + (0.3
        //         * ray_color(
        //             &Ray {
        //                 origin: rec.point,
        //                 direction,
        //             },
        //             world,
        //             bounces - 1,
        //         ));
    }
	
    return SKY_COLOR;
}

impl Ray {
    pub fn new(origin: Point, direction: Point) -> Ray {
        return Ray { origin, direction };
    }

    pub fn at(&self, distance: f64) -> Point {
        return self.origin + distance * self.direction;
    }
}
