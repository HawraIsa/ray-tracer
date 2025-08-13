# RT - A Basic Ray Tracer
This project renders simple scenes (sphere, plane, cube, cylinder) with diffuse and reflective materials, basic hard/soft shadows, and a pinhole camera.

## Table of contents
- [Project Structure](#project-structure)
- [How to run](#how-to-run)
- [Scenes](#scenes-built-in)
- [Documentation](#documentation--how-to-use)
- [Documentation-Create-an-element](#create-an-element-add-objects)
- [Documentation-Change-brightness](#change-brightness)
- [Documentation-Move-the-camera](#move-the-camera-and-change-fov)
- [Performance-tips](#performance-tips)

## Features
- Pinhole camera with adjustable origin and focal length (controls FOV)

- Diffuse & reflective materials

- Simple soft-shadow sampling

- Multiple predefined scenes selectable via CLI

- Outputs PPM (image.ppm)

## Project Structure
.
├── image.ppm             # rendered image
├── main.rs               # CLI, scene setup, brightness, render loop
├── ppm
│   └── mod.rs            # PPM writer (create file + write pixels)
└── tracer
    ├── camera.rs         # camera + rays
    ├── color.rs          # Color = Point + PPM helpers
    ├── hit.rs            # Hittable trait + HittableList
    ├── mod.rs            
    ├── point.rs          # 3D vector math (+ rotation helpers, randoms)
    ├── ray.rs            # ray_color (shading, shadows, reflection)
    └── shape.rs          # All shapes + Reflect type

## How to run

    ```bash
        ## from /rt
        cargo run --release -- -s 2

        ## OR with brightness
        cargo run --release -- -s 3 -b 0.85

    ```

    -s <int> chooses the scene (0, 1, 2, 3, 4).

    -b <0.0..1.0> sets global brightness.

Output is written to image.ppm in the project root with this header

```
    P3
    <width> <height>
    255

```

## Scenes (built-in)
0: Single sphere over ground

1: Same idea with lower default brightness

2: Mixed primitives (cube, sphere, cylinder, plane)

3: Same as scene 2 with a different camera position

4: Cornell-box style test

# Documentation : How to use

what the names mean :
- **World** = a list of objects to render.
- **Object** = *Sphere*, *Plane*, *Cube*, or *Cylinder*.
- **Color** = *Point {x,y,z}* (x=R, y=G, z=B), each 0.0..1.0.
- **Material** = *Reflect_type::Diffuse* (matte) or *Reflect_type::Reflect* (mirror-like).

## Create an element (add Objects)

Objects implement **Hittable** and are stored in a **HittableList**. Materials are selected via *Reflect_type* and colors are Point { x, y, z } with each channel in 0.0..1.0.
``` rust
use crate::tracer::{
    hit::HittableList,
    point::Point,
    shape::{Sphere, Plane, Cube, Cylinder, Reflect_type},
};

// Start with an empty world (list of objects)
let mut world = HittableList { objects: vec![] };

// Sphere
world.add(Box::new(Sphere {
    position: Point { x: 0.0, y: 0.0, z: -1.0 }, // where it sits
    radius: 0.5,                                   // size
    color:  Point { x: 0.9, y: 0.2, z: 0.2 },      // red-ish color
    reflect_type: Reflect_type::Diffuse,           // matte
}));

// Plane (floor)
world.add(Box::new(Plane {
    position: Point { x: 0.0, y: -0.5, z: -1.0 },  // drop it down a bit
    size: 10.0,
    rotation: Point { x: 0.0, y: 1.0, z: 0.0 },    // up-facing normal
    color: Point { x: 0.75, y: 0.75, z: 0.75 },    // light gray
    reflect_type: Reflect_type::Diffuse,           // diffuse
}));

// Cube
world.add(Box::new(Cube {
    position: Point { x: 0.8, y: -0.2, z: -1.2 },
    size: 0.5,
    rotation: Point::rotation_in_deg(0.0, 25.0, 0.0), // rotate 25° around Y
    color: Point { x: 0.1, y: 0.1, z: 1.0 },          // blue
    reflect_type: Reflect_type::Reflect,              // mirror‑like
}));

// Cylinder
world.add(Box::new(Cylinder {
    position: Point { x: -0.8, y: 0.0, z: -1.2 },
    size: 0.8,                                        // used by current impl
    color: Point { x: 0.1, y: 0.8, z: 0.2 },          // green
    reflect_type: Reflect_type::Diffuse,
}));


```
### Tips :
    - for planes/walls, the **rotation** field is in *radians*. If you prefer degrees, use *Point::rotation_in_deg(ax, ay, az)* .

    - colors are simple floats: *0.0* (black) to *1.0* (full). Example: white is {*1.0,1.0,1.0*} or you may research RGP colors.


## Change brightness
Brightness can be changed from either the code or from the the terminal args

**From command line**
```bash
    # Darker
    cargo run -- -s 2 -b 0.6
    # Brighter
    cargo run -- -s 2 -b 1.0
```

**Inside the code**
```rust
    // Defaults in main.rs
    const DEFAULT_BRIGHTNESS: f64 = 1.0;   // normal
    const DEFAULT_BRIGHTNESS_1: f64 = 0.5; // scene 1 uses a lower default
```

- You can also pass a value when writing each pixel. In simple terms: we multiply the color by brightness before saving it like this:

```rust
    // Example call site (conceptual)
    write_color_to_file(&mut file, &ray_color(&r, &world, bounces), /*brightness=*/ 0.9);
```

Good ranges: 0.6 (darker) to 1.0 (normal). Values above 1.0 can clip highlights.

## Move the camera (and change FOV)
    The camera is built with: **Camera::new(origin, aspect_ratio, focal_length)**.

    *origin* = where the camera is in 3D.
    *aspect_ratio* = **width as f64 / height as f64**. It should match your image size.
    *focal_length* = zoom amount. Bigger = zoom in (narrow view). Smaller = zoom out (wide view)

    ```rust
        use crate::tracer::{camera::Camera, point::Point};

        let width: i32 = 800;
        let height: i32 = 600;
        let aspect_ratio = width as f64 / height as f64;

        // Try moving the camera around by changing origin
        let camera = Camera::new(
            Point { x: 1.0, y: 1.0, z: 2.0 }, // e.g. move up/right/back
            aspect_ratio,
            1.0, // increase to zoom in, decrease to zoom out
        );

    ```

to animate the camera, change the *origin* over time and keep calling **camera.get_ray(u, v)** inside your render loop.

Common issues : 
    - If the image looks stretched, double‑check *aspect_ratio* matches your *width/height*.

    - If objects look huge or tiny, tweak *focal_length*.


## Image output
this project writes a plain PPM(P3) file named *image.ppm*. You can view it in root.

## Performance tips
- use *cargo run --release* for final renders as rendering time grows with resolution. Use debug while testing, release for finals.
- lower the number of light bounces in *main.rs* for speed.
- Debug builds use a smaller resolution automatically.



