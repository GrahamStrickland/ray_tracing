use crate::vec3::Vec3;

pub type Color = Vec3;

pub fn write_color<T>(out: &mut T, pixel_color: Color) -> Result<(), std::io::Error>
where
    T: std::io::Write,
{
    let r = pixel_color.x();
    let g = pixel_color.y();
    let b = pixel_color.z();

    // Translate the [0,1] component values to the byte range [0,255].
    let rbyte = (255.999 * r) as u8;
    let gbyte = (255.999 * g) as u8;
    let bbyte = (255.999 * b) as u8;

    out.write_fmt(format_args!("{} {} {}\n", rbyte, gbyte, bbyte))
}
