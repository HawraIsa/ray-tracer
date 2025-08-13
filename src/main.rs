mod ppm;
mod tracer;

use std::env::args;
use std::i32;

use crate::ppm::{create_ppm_file, write_color_to_file};
use crate::tracer::camera::Camera;
use crate::tracer::hit::HittableList;
use crate::tracer::point::Point;
use crate::tracer::ray::ray_color;
use crate::tracer::shape::{Cube, Plane, Reflect_type, Sphere, Cylinder};

const IMAGE_PATH: &str = "image.ppm";
const DEFAULT_BRIGHTNESS: f64 = 1.0;
const DEFAULT_BRIGHTNESS_1: f64 = 0.5; // for scene 1

// will use different resolution if using debug mode to improve performance
#[cfg(debug_assertions)]
const IMAGE_RES: (i32, i32) = (400, 300); // debug resolution
#[cfg(not(debug_assertions))]
const IMAGE_RES: (i32, i32) = (800, 600); // release resolution

fn main() {
    const width: i32 = IMAGE_RES.0;
    const height: i32 = IMAGE_RES.1;
    let aspect_ratio = width as f64 / height as f64; // difference between width and height of the image
    let bounces = 4; // how many times can a ray bounce

    let (scene, brightness) = get_args();
    if brightness > 1.0 || brightness < 0.0 {
        eprintln!("Brightness value not allowed: {brightness}");
        return;
    }
    println!("Started rendering image");
    println!("Brightness: {brightness}");
    println!("Scene: {scene}");

    // camera
    let camera = Camera::new(
        match scene {
            // change camera for scene index 3
            3 => Point {
                x: 1.0,
                y: 1.0,
                z: 2.0,
            },
            _ => Point {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
        },
        aspect_ratio,
        1.0, // focal length can control the FOV of the camera, higher values zoom in and lower ones zoom out
    );

    // World
    let world = match scene {
        0 => HittableList {
            objects: vec![Box::new(Sphere {
                position: Point {
                    x: 0.0,
                    y: 0.0,
                    z: -1.0,
                },
                radius: 0.5,
                color: Point {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                }, // red
                reflect_type: Reflect_type::Diffuse,
            })],
        },
        1 => HittableList {
            objects: vec![
                Box::new(Cube {
                    position: Point {
                        x: 1.0,
                        y: -1.0,
                        z: -1.0,
                    },
                    size: 1.0,
                    rotation: Point {
                        x: 0.0,
                        y: 1.0,
                        z: 0.0,
                    },
                    color: Point {
                        x: 1.0,
                        y: 0.0,
                        z: 0.0,
                    }, // red
                    reflect_type: Reflect_type::Diffuse,
                }),
                Box::new(Plane {
                    // Floor
                    position: Point {
                        x: 0.0,
                        y: -1.5,
                        z: -1.0,
                    },
                    size: 10.0,
                    rotation: Point {
                        x: 0.0,
                        y: 1.0,
                        z: 0.0,
                    },
                    color: Point {
                        x: 0.75,
                        y: 0.75,
                        z: 0.75,
                    }, // light gray
                    reflect_type: Reflect_type::Diffuse,
                }),
            ],
        },
        2 | 3 => HittableList {
            objects: vec![
                Box::new(Sphere {
                    position: Point {
                        x: 0.0,
                        y: 0.0,
                        z: -1.0,
                    },
                    radius: 0.5,
                    color: Point {
                        x: 1.0,
                        y: 0.0,
                        z: 0.0,
                    }, // red
                    reflect_type: Reflect_type::Diffuse,
                }),
                Box::new(Cube {
                    position: Point {
                        x: 1.0,
                        y: 0.0,
                        z: -1.0,
                    },
                    size: 1.0,
                    rotation: Point {
                        x: 0.0,
                        y: 1.0,
                        z: 0.0,
                    },
                    color: Point {
                        x: 0.0,
                        y: 0.0,
                        z: 1.0,
                    }, // blue
                    reflect_type: Reflect_type::Reflect,
                }),
                Box::new(Cylinder {
                    position: Point {
                        x: -1.0,
                        y: 0.0,
                        z: -1.0,
                    },
                    size: 1.0,
                    color: Point {
                        x: 0.0,
                        y: 1.0,
                        z: 0.0,
                    }, // green
                    reflect_type: Reflect_type::Diffuse,
                }),
                Box::new(Plane {
                    // Floor
                    position: Point {
                        x: 0.0,
                        y: -0.5,
                        z: -1.0,
                    },
                    size: 5.0,
                    rotation: Point {
                        x: 0.0,
                        y: 1.0,
                        z: 0.0,
                    },
                    color: Point {
                        x: 1.0,
                        y: 0.85,
                        z: 0.2,
                    }, // bright yellowish
                    reflect_type: Reflect_type::Diffuse,
                }),
            ],
        },
        4 => HittableList {
            // Cornell box
            objects: vec![
                Box::new(Sphere {
                    position: Point {
                        x: 0.5,
                        y: -0.25,
                        z: -0.1,
                    },
                    radius: 0.25,
                    color: Point {
                        x: 1.0,
                        y: 1.0,
                        z: 1.0,
                    }, // white
                    reflect_type: Reflect_type::Reflect,
                }),
                Box::new(Sphere {
                    position: Point {
                        x: -0.5,
                        y: -0.25,
                        z: -0.5,
                    },
                    radius: 0.25,
                    color: Point {
                        x: 1.0,
                        y: 1.0,
                        z: 1.0,
                    }, // white
                    reflect_type: Reflect_type::Reflect,
                }),
                Box::new(Plane {
                    // Floor
                    position: Point {
                        x: 0.0,
                        y: -0.5,
                        z: -1.0,
                    },
                    size: 3.0,
                    rotation: Point {
                        x: 0.0,
                        y: -1.0,
                        z: 0.0,
                    },
                    color: Point {
                        x: 1.0,
                        y: 1.0,
                        z: 1.0,
                    }, // White
                    reflect_type: Reflect_type::Diffuse,
                }),
                Box::new(Plane {
                    // Ceiling
                    position: Point {
                        x: 0.0,
                        y: 1.0,
                        z: -1.0,
                    },
                    size: 3.0,
                    rotation: Point {
                        x: 0.0,
                        y: -1.0,
                        z: 0.0,
                    },
                    color: Point {
                        x: 1.0,
                        y: 1.0,
                        z: 1.0,
                    }, // White
                    reflect_type: Reflect_type::Diffuse,
                }),
                Box::new(Plane {
                    // Back
                    position: Point {
                        x: 0.0,
                        y: 1.0,
                        z: -1.0,
                    },
                    size: 3.0,
                    rotation: Point {
                        x: 0.0,
                        y: 0.0,
                        z: 2.0,
                    },
                    color: Point {
                        x: 1.0,
                        y: 1.0,
                        z: 1.0,
                    }, // White
                    reflect_type: Reflect_type::Diffuse,
                }),
                Box::new(Plane {
                    // Left Wall
                    position: Point {
                        x: -1.0,
                        y: 1.0,
                        z: -1.0,
                    },
                    size: 3.0,
                    rotation: Point::rotation_in_deg(180.0, 0.0, 0.0),
                    color: Point {
                        x: 1.0,
                        y: 0.0,
                        z: 0.0,
                    }, // red
                    reflect_type: Reflect_type::Diffuse,
                }),
                Box::new(Plane {
                    // Right Wall
                    position: Point {
                        x: 1.0,
                        y: 1.0,
                        z: -1.0,
                    },
                    size: 3.0,
                    rotation: Point::rotation_in_deg(180.0, 0.0, 0.0),
                    color: Point {
                        x: 0.0,
                        y: 0.0,
                        z: 1.0,
                    }, // blue
                    reflect_type: Reflect_type::Diffuse,
                }),
            ],
        },
        _ => {
            eprintln!("Scene index: {scene} not found");
            return;
        }
    };

    let result = create_ppm_file(IMAGE_PATH, width, height);

    if result.is_ok() {
        let mut file = result.unwrap();

        // start rendering
        for j in (0..height).rev() {
            print!("\rLines remaining: {}", j); // show the progress \r is to write over itself
            for i in 0..width {
                let u = (i as f64) / (width - 1) as f64; // get the pixel positions
                let v = (j as f64) / (height - 1) as f64;
                let r = camera.get_ray(u, v);
                write_color_to_file(&mut file, &ray_color(&r, &world, bounces), brightness);
            }
        }
        println!("\nDone.");
    } else if result.is_err() {
        eprintln!("Error creating file: {}", result.unwrap_err());
    }
}

fn get_args() -> (i32, f64) {
    // parse command line arguments
    let args = args().collect::<Vec<String>>();
    let mut scene = 0;
    let mut brightness = DEFAULT_BRIGHTNESS;
    for (i, arg) in args.iter().enumerate() {
        if arg == "-s" {
            let res = args[i + 1].parse::<i32>();
            if res.is_ok() {
                scene = res.unwrap();
            } else if res.is_err() {
                eprintln!("Error parsing scene number: {}", res.unwrap_err());
            }
        } else if arg == "-b" {
            let res = args[i + 1].parse::<f64>();
            if res.is_ok() {
                brightness = res.unwrap();
            } else if res.is_err() {
                eprintln!("Error parsing brightness value: {}", res.unwrap_err());
            }
        }
    }
    if scene == 1 && !args.contains(&"-b".to_string()) && brightness == DEFAULT_BRIGHTNESS {
        println!("Override brightness for scene index 1");
        brightness = DEFAULT_BRIGHTNESS_1;
    }
    return (scene, brightness);
}
