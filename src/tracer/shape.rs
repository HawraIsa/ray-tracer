use std::f64::consts::PI;

use crate::tracer::{
    hit::{HitRecord, Hittable},
    point::{Point, dot},
    ray::Ray,
};

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum Reflect_type {
    Reflect,
    #[default]
    Diffuse,
}

// ball
pub struct Sphere {
    pub position: Point,
    pub radius: f64,
    pub color: Point,
    pub reflect_type: Reflect_type,
}

// the code to check if the ray has collided with the sphere
impl Hittable for Sphere {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64, rec: &mut super::hit::HitRecord) -> bool {
        let oc = ray.origin - self.position;
        let a = ray.direction.length_squared();
        let half_b = dot(oc, ray.direction);
        let c = oc.length_squared() - self.radius * self.radius;
        let d = half_b * half_b - a * c;
        if d < 0.0 {
            // ray didn't hit the sphere
            return false;
        }

        let sqrt_d = f64::sqrt(d);

        let mut root = (-half_b - sqrt_d) / a;
        if root <= t_min || t_max <= root {
            root = (-half_b + sqrt_d) / a;
            if root <= t_min || t_max <= root {
                return false;
            }
        }

        rec.distance = root;
        rec.point = ray.at(root);
        rec.set_face_normal(ray, (rec.point - self.position) / self.radius);
        rec.color = self.color;
        rec.reflect_type = self.reflect_type;

        return true;
    }
}

pub struct Plane {
    pub position: Point,
    pub rotation: Point,
    pub size: f64,
    pub color: Point,
    pub reflect_type: Reflect_type,
}

impl Hittable for Plane {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64, rec: &mut super::hit::HitRecord) -> bool {
        let denom = dot(-self.rotation, ray.direction);
        if denom.abs() > f64::EPSILON {
            let t = dot(-self.rotation, self.position - ray.origin) / denom;
            if t >= 0.0 && t < t_max && t > t_min {
                let p = ray.origin + ray.direction * t;
                let v = p - self.position;
                let left = Point {
                    x: self.rotation.y.abs(),
                    y: self.rotation.z.abs(),
                    z: self.rotation.x.abs(),
                }
                .normalize();
                let up = Point {
                    x: self.rotation.z.abs(),
                    y: self.rotation.x.abs(),
                    z: self.rotation.y.abs(),
                }
                .normalize();
                if dot(v, left).abs() <= (self.size * 0.5) && dot(v, up).abs() <= (self.size * 0.5)
                {
                    rec.distance = t;
                    rec.point = p;
                    rec.set_face_normal(ray, self.rotation);
                    rec.color = self.color;
                    rec.reflect_type = self.reflect_type;
                    return true;
                }
            }
        }

        return false;
    }
}

pub struct Cube {
    pub position: Point,
    pub rotation: Point,
    pub size: f64,
    pub color: Point,
    pub reflect_type: Reflect_type,
}

impl Hittable for Cube {
    // internally cube is simply 6 planes
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64, rec: &mut super::hit::HitRecord) -> bool {
        let mut temp_rec = HitRecord::new();
        let mut hit = false;
        let mut closest = t_max; // the distance to the closest object found

        let objects: Vec<Plane> = vec![
            Plane {
                // Top
                position: Point {
                    x: self.position.x,
                    y: self.position.y + (self.size * 0.5),
                    z: self.position.z,
                },
                size: self.size,
                rotation: Point {
                    x: self.rotation.x,
                    y: self.rotation.y + 1.0,
                    z: self.rotation.z,
                },
                color: self.color,
                reflect_type: self.reflect_type,
            },
            Plane {
                // Bottom
                position: Point {
                    x: self.position.x,
                    y: self.position.y - (self.size * 0.5),
                    z: self.position.z,
                },
                size: self.size,
                rotation: Point {
                    x: self.rotation.x,
                    y: self.rotation.y + 1.0,
                    z: self.rotation.z,
                },
                color: self.color,
                reflect_type: self.reflect_type,
            },
            Plane {
                // Left
                position: Point {
                    x: self.position.x - (self.size * 0.5),
                    y: self.position.y,
                    z: self.position.z,
                },
                size: self.size,
                rotation: Point {
                    x: self.rotation.x + 1.0,
                    y: self.rotation.y - 1.0,
                    z: self.rotation.z,
                },
                color: self.color,
                reflect_type: self.reflect_type,
            },
            Plane {
                // Right
                position: Point {
                    x: self.position.x + (self.size * 0.5),
                    y: self.position.y,
                    z: self.position.z,
                },
                size: self.size,
                rotation: Point {
                    x: self.rotation.x + 1.0,
                    y: self.rotation.y - 1.0,
                    z: self.rotation.z,
                },
                color: self.color,
                reflect_type: self.reflect_type,
            },
            Plane {
                // Back
                position: Point {
                    x: self.position.x,
                    y: self.position.y,
                    z: self.position.z - (self.size * 0.5),
                },
                size: self.size,
                rotation: Point {
                    x: self.rotation.x,
                    y: self.rotation.y - 1.0,
                    z: self.rotation.z + PI,
                },
                color: self.color,
                reflect_type: self.reflect_type,
            },
            Plane {
                // Back
                position: Point {
                    x: self.position.x,
                    y: self.position.y,
                    z: self.position.z + (self.size * 0.5),
                },
                size: self.size,
                rotation: Point {
                    x: self.rotation.x,
                    y: self.rotation.y - 1.0,
                    z: self.rotation.z + PI,
                },
                color: self.color,
                reflect_type: self.reflect_type,
            },
        ];

        for obj in &objects {
            if obj.hit(ray, t_min, closest, &mut temp_rec) {
                hit = true;
                closest = temp_rec.distance;
                *rec = temp_rec.clone();
            }
        }
        return hit;
    }
}

pub struct Cylinder {
    pub position: Point,
    pub size: f64,
    pub color: Point,
    pub reflect_type: Reflect_type,
}

impl Hittable for Cylinder {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool {
        let radius = self.size / 2.0;
        let height = self.size;
        let half_height = height / 2.0;

        let oc = ray.origin - self.position;
        let dir = ray.direction;

        let a = dir.x * dir.x + dir.z * dir.z;
        let b = 2.0 * (oc.x * dir.x + oc.z * dir.z);
        let c = oc.x * oc.x + oc.z * oc.z - radius * radius;

        let mut hit_anything = false;
        let mut closest_t = t_max;
        let mut temp_rec = HitRecord::new();

        // Check hit on cylindrical side
        let discriminant = b * b - 4.0 * a * c;
        if discriminant >= 0.0 {
            let sqrt_d = discriminant.sqrt();
            for &sign in &[-1.0, 1.0] {
                let t = (-b + sign * sqrt_d) / (2.0 * a);
                if t < t_min || t > closest_t {
                    continue;
                }

                let point = ray.at(t);
                let y = point.y - self.position.y;
                if y >= -half_height && y <= half_height {
                    temp_rec.distance = t;
                    temp_rec.point = point;
                    let normal = Point {
                        x: (point.x - self.position.x) / radius,
                        y: 0.0,
                        z: (point.z - self.position.z) / radius,
                    };
                    temp_rec.set_face_normal(ray, normal.normalize());
                    temp_rec.color = self.color;
                    temp_rec.reflect_type = self.reflect_type;

                    hit_anything = true;
                    closest_t = t;
                    *rec = temp_rec.clone();
                }
            }
        }

        // Check bottom cap
        let cap_y = self.position.y - half_height;
        if dir.y.abs() > 1e-6 {
            let t = (cap_y - ray.origin.y) / dir.y;
            if t >= t_min && t <= closest_t {
                let point = ray.at(t);
                let dx = point.x - self.position.x;
                let dz = point.z - self.position.z;
                if dx * dx + dz * dz <= radius * radius {
                    let normal = Point { x: 0.0, y: -1.0, z: 0.0 };
                    temp_rec.distance = t;
                    temp_rec.point = point;
                    temp_rec.set_face_normal(ray, normal);
                    temp_rec.color = self.color;
                    temp_rec.reflect_type = self.reflect_type;

                    hit_anything = true;
                    closest_t = t;
                    *rec = temp_rec.clone();
                }
            }
        }

        // Check top cap
        let cap_y = self.position.y + half_height;
        if dir.y.abs() > 1e-6 {
            let t = (cap_y - ray.origin.y) / dir.y;
            if t >= t_min && t <= closest_t {
                let point = ray.at(t);
                let dx = point.x - self.position.x;
                let dz = point.z - self.position.z;
                if dx * dx + dz * dz <= radius * radius {
                    let normal = Point { x: 0.0, y: 1.0, z: 0.0 };
                    temp_rec.distance = t;
                    temp_rec.point = point;
                    temp_rec.set_face_normal(ray, normal);
                    temp_rec.color = self.color;
                    temp_rec.reflect_type = self.reflect_type;

                    hit_anything = true;
                    *rec = temp_rec;
                }
            }
        }

        hit_anything
    }
}
