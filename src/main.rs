mod vec3;

use vec3::Vec3;

fn main() {
    // Image
    let image_width = 256;
    let image_height = 256;

    // Render

    println!("P3\n{} {}\n255", image_width, image_height);

    for j in 0..image_height {
        eprint!("\rScanlines remaining: {} ", (image_height - j));
        for i in 0..image_width {
            let r = f64::from(i) / f64::from(image_width - 1);
            let g = f64::from(j) / f64::from(image_height - 1);
            let b: f64 = 0.0;

            let ir = (255.999 * r).round();
            let ig = (255.999 * g).round();
            let ib = (255.999 * b).round();

            println!("{} {} {}", ir, ig, ib);
        }
    }

    eprintln!("\rDone.                 ");
}
