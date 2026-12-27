mod color;
mod vec3;

use color::{Color, write_color};

fn main() {
    // Image
    let image_width = 256;
    let image_height = 256;

    // Render

    println!("P3\n{} {}\n255", image_width, image_height);

    for j in 0..image_height {
        eprint!("\rScanlines remaining: {} ", (image_height - j));
        for i in 0..image_width {
            let pixel_color = Color::new(
                f64::from(i) / f64::from(image_width - 1),
                f64::from(j) / f64::from(image_height - 1),
                0.0,
            );
            match write_color(&mut std::io::stdout(), &pixel_color) {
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
