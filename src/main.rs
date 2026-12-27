mod color;
mod hittable;
mod hittable_list;
mod interval;
mod ray;
mod rtweekend;
mod sphere;
mod vec3;

use std::rc::Rc;

use color::{Color, write_color};
use hittable::Hittable;
use hittable_list::HittableList;
use interval::Interval;
use ray::Ray;
use rtweekend::INFINITY;
use sphere::Sphere;
use vec3::{Point3, Vec3, unit_vector};

fn ray_color(r: Ray, world: Rc<dyn Hittable>) -> Color {
    match world.hit(r, Interval::new(0.0, INFINITY)) {
        Some(hr) => {
            return 0.5 * (hr.normal + Color::new(1.0, 1.0, 1.0));
        }
        None => (),
    }

    let unit_direction = unit_vector(r.direction());
    let a = 0.5 * (unit_direction.y() + 1.0);
    (1.0 - a) * Color::new(1.0, 1.0, 1.0) + a * Color::new(0.5, 0.7, 1.0)
}

fn main() {
    // Image

    let aspect_ratio = 16.0 / 9.0;
    let image_width = 400;

    // Calculate the image height, and ensure that it's at least 1.
    let mut image_height = (f64::from(image_width) / aspect_ratio).round();
    image_height = if image_height < 1.0 {
        1.0
    } else {
        image_height
    };

    // World
    let mut world_list = HittableList::default();

    world_list.add(Rc::new(Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5)));
    world_list.add(Rc::new(Sphere::new(Point3::new(0.0, -100.5, -1.0), 100.0)));
    let world = Rc::new(world_list);

    // Camera

    let focal_length = 1.0;
    let viewport_height = 2.0;
    let viewport_width = viewport_height * (f64::from(image_width) / image_height);
    let camera_center = Point3::default();

    // Calculate the vectors across the horizontal and down the vertical viewport edges.
    let viewport_u = Vec3::new(viewport_width, 0.0, 0.0);
    let viewport_v = Vec3::new(0.0, -viewport_height, 0.0);

    // Calculate the horizontal and vertical delta vectors from pixel to pixel.
    let pixel_delta_u = viewport_u / f64::from(image_width);
    let pixel_delta_v = viewport_v / image_height;

    // Calculate the location of the upper left pixel.
    let viewport_upper_left =
        camera_center - Vec3::new(0.0, 0.0, focal_length) - viewport_u / 2.0 - viewport_v / 2.0;
    let pixel00_loc = viewport_upper_left + 0.5 * (pixel_delta_u + pixel_delta_v);

    // Render

    println!("P3\n{} {}\n255\n", image_width, image_height);

    for j in 0..image_height as i32 {
        eprint!("\rScanlines remaining: {} ", (image_height as i32 - j));
        for i in 0..image_width {
            let pixel_center =
                pixel00_loc + (f64::from(i) * pixel_delta_u) + (f64::from(j) * pixel_delta_v);
            let ray_direction = pixel_center - camera_center;
            let r = Ray::new(camera_center, ray_direction);

            let pixel_color = ray_color(r, world.clone());
            match write_color(&mut std::io::stdout(), pixel_color) {
                Ok(()) => continue,
                Err(e) => {
                    eprintln!("{}", e);
                    return;
                }
            }
        }
    }

    eprintln!("\rDone.                 ");
}
