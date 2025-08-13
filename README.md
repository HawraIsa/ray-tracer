# RT - Ray Tracer

RT is a small ray tracer that renders simple 3D scenes (sphere, cube, cylinder, plane) into a 2D PPM image.
It supports basic lighting (brightness + shadows) and a simple reflection mode.

`Default output file: image.ppm`

## Table of contents
- [QuickStart](#quick-start)
- [CLI_flags](#cli-flags)
- [Resolution](#resolution)
- [Built-inScenes](#built-in-scenes)
- [Cargo-Run-examples](#examples)
- [How-it-works](#how-to-works)
- [Main-modules](#main-modules)
- [Documentation](#documentaion)


## Quick Start

```bash
  # Fast (lower-resolution) debug build: 400×300
  cargo run -- -s 2 -b 0.9

  # High-quality release build: 800×600
  cargo run --release -- -s 2 -b 0.9

```

## CLI Flags
  + `-s <index>` : choose a scene (see “Built-in scenes”).
  + `-b <0.0..1.0>` : set brightness (global multiplier).

## Resolution
  + Debug builds render 400×300.
  + Release builds render 800×600.
  
  * You can change these in main.rs (IMAGE_RES under the #[cfg(...)] blocks).

## Built-in scenes

  **Scene**  |            **What it shows**       |    **Notes**
  ---------------------------------------------------------------------------
  `0`        | A red sphere (over a ground plane) |   Reference image
             |                                    |    
  ---------------------------------------------------------------------------
  `1`        | A plane + cube                     |   Auto-dims to `0.5`
             |                                    |   brightness if `-b` 
             |                                    |   is not passed
  ---------------------------------------------------------------------------
  `2`        | All objects: 1 cube, 1 sphere,     |   Main demo
             |    1 cylindar, and a plane         |
             |                                    |    
  ---------------------------------------------------------------------------
  `3`        | Same as scene 2, but with the      |   Main demo but with
             |    camera moved.                   |   different perspective
             |                                    |    
  ---------------------------------------------------------------------------


## Examples

```bash

  cargo run -- -s 0 -b 1.0              # sphere
  cargo run -- -s 1                     # plane + cube (auto brightness 0.5)
  cargo run -- -s 2 -b 0.9              # all objects
  cargo run -- -s 3 -b 0.9              # all objects, camera moved

```

## How to works
  1. we shoot a `ray per pixel` from a virtual camera into the scene.
  2. each object implements `Hittable::hit(...)`, so we can test ray object intersections.
  3. when a ray hits: we shade the point (color + simple shadows). the function `ray_color`(in tracer/ray.rs) does this, with a small recursion limit (bounces).

  ## Main modules

  + **tracer/shape.rs** : Sphere, Cube, Cylinder, Plane ( + Reflect_type).
  + **tracer/camera.rs**: Camera + get_ray
  + **tracer/ray.rs**   : ray_color (shading, shadows, reflection).
  + **ppm/mod.rs**      : write `P3` PPM files (create_ppm_file, write_color_to_file).

  ## Documentaion

    in `Docs.md`

