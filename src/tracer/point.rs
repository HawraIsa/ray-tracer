use std::{
    f64::consts::PI, fmt::{Display, Formatter, Result}, ops::{Add, Div, Mul, Neg, Sub}
};

use rand::Rng;

#[derive(Default, Debug, Clone, Copy)]
pub struct Point {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Point {
    pub fn length(&self) -> f64 {
        return f64::sqrt(self.length_squared());
    }

    pub fn length_squared(&self) -> f64 {
        return self.x * self.x + self.y * self.y + self.z * self.z;
    }

    // direction of point limited to 1.0
    pub fn normalize(self) -> Point {
        return self / self.length();
    }

    // generate random Point
    pub fn random() -> Point {
        return Point {
            x: rand::rng().random(),
            y: rand::rng().random(),
            z: rand::rng().random(),
        };
    }

    // generate random point within the range specified
    pub fn random_range(min: f64, max: f64) -> Point {
        return Point {
            x: min + (max - min) * rand::rng().random::<f64>(),
            y: min + (max - min) * rand::rng().random::<f64>(),
            z: min + (max - min) * rand::rng().random::<f64>(),
        };
    }

    // get a suitable random point
    pub fn random_in_unit_sphere() -> Point {
        loop {
            let p = Point::random_range(-1.0, 1.0);
            if p.length_squared() >= 1.0 {
                continue;
            }
            return p;
        }
    }

    pub fn rotation_in_deg(x: f64, y: f64, z:f64) -> Point {
        return Point {
            x: x * (PI / 180.0),
            y: y * (PI / 180.0),
            z: z * (PI / 180.0),
        };
    }
}

impl Display for Point {
    fn fmt(&self, f: &mut Formatter) -> Result {
        write!(f, "{}, {}, {}", self.x, self.y, self.z)
    }
}

// math support for the points
impl Add for Point {
    type Output = Point;
    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
            z: self.z + other.z,
        }
    }
}

impl Mul for Point {
    type Output = Point;
    fn mul(self, other: Point) -> Point {
        Point {
            x: self.x * other.x,
            y: self.y * other.y,
            z: self.z * other.z,
        }
    }
}

impl Mul<f64> for Point {
    type Output = Point;
    fn mul(self, t: f64) -> Point {
        Point {
            x: self.x * t,
            y: self.y * t,
            z: self.z * t,
        }
    }
}

impl Mul<Point> for f64 {
    type Output = Point;
    fn mul(self, p: Point) -> Point {
        Point {
            x: self * p.x,
            y: self * p.y,
            z: self * p.z,
        }
    }
}

impl Div<f64> for Point {
    type Output = Point;
    fn div(self, v: f64) -> Point {
        Point {
            x: self.x / v,
            y: self.y / v,
            z: self.z / v,
        }
    }
}

impl Sub for Point {
    type Output = Point;
    fn sub(self, other: Point) -> Point {
        Point {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
        }
    }
}

impl Neg for Point {
    type Output = Point;

    fn neg(self) -> Point {
        return Point {
            x: -self.x,
            y: -self.y,
            z: -self.z,
        };
    }
}

// dot product of the two points, sum of products
pub fn dot(f: Point, o: Point) -> f64 {
    return f.x * o.x + f.y * o.y + f.z * o.z;
}
