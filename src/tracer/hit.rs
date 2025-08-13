use crate::tracer::{point::{dot, Point}, ray::Ray, shape::Reflect_type};

#[derive(Default, Clone, Copy)]
pub struct HitRecord {
    pub point: Point,
    pub normal: Point,
    pub distance: f64,
	pub color: Point,
    pub reflect_type: Reflect_type,
	pub is_front: bool,
} // record the point the was collided by the ray

impl HitRecord {
    pub fn new() -> HitRecord {
        return Default::default();
    }

	pub fn set_face_normal(&mut self, ray: &Ray, out_normal: Point) {
		self.is_front = dot(ray.direction, out_normal) < 0.0;
		if self.is_front {
			self.normal = out_normal;
		} else {
			self.normal = -out_normal;
		}
	}
}

pub trait Hittable {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool;
}

// hold all the objects the implement hittable
pub struct HittableList {
    pub objects: Vec<Box<dyn Hittable>>,
}

impl HittableList {
    // add new object to the list
    pub fn add(&mut self, object: Box<dyn Hittable>) {
        self.objects.push(object);
    }
}

impl Hittable for HittableList {
    // check all the object to see get the closest hit to the camera
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool {
        let mut temp_rec = HitRecord::new();
        let mut hit = false;
        let mut closest = t_max; // the distance to the closest object found

        for obj in &self.objects {
            if obj.hit(ray, t_min, closest, &mut temp_rec) {
                hit = true;
                closest = temp_rec.distance;
                *rec = temp_rec.clone();
            }
        }
        return hit;
    }
}
