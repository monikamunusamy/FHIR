use printpdf::image_crate::{ImageBuffer, Rgb, io::Reader as ImageReader};
use std::fs;
use std::path::Path;

const SOURCE_DIR: &str = "templates/page_previews";
const OUTPUT_DIR: &str = "templates/page_previews_cleaned";
const SOLID_INK_THRESHOLD: u8 = 158;
const EDGE_INK_THRESHOLD: u8 = 212;
const SHADOW_THRESHOLD: u8 = 232;

fn main() -> std::io::Result<()> {
    fs::create_dir_all(OUTPUT_DIR)?;
    for page in 1..=5 {
        let input = Path::new(SOURCE_DIR).join(format!("page_{page}.png"));
        let output = Path::new(OUTPUT_DIR).join(format!("page_{page}.png"));
        clean_page(&input, &output)?;
        println!("cleaned {} -> {}", input.display(), output.display());
    }
    Ok(())
}

fn clean_page(input: &Path, output: &Path) -> std::io::Result<()> {
    let image = ImageReader::open(input)
        .map_err(std::io::Error::other)?
        .decode()
        .map_err(std::io::Error::other)?
        .to_luma8();
    let (width, height) = image.dimensions();

    let mut cleaned = ImageBuffer::from_pixel(width, height, Rgb([255_u8, 255_u8, 255_u8]));
    for y in 0..height {
        for x in 0..width {
            let value = image.get_pixel(x, y).0[0];
            if value < SOLID_INK_THRESHOLD {
                let ink = ((value as f32) * 0.82).round().clamp(0.0, 145.0) as u8;
                cleaned.put_pixel(x, y, Rgb([ink, ink, ink]));
            } else if value < EDGE_INK_THRESHOLD && has_solid_neighbor(&image, x, y, 2) {
                let ink = ((value as f32) * 0.94).round().clamp(145.0, 205.0) as u8;
                cleaned.put_pixel(x, y, Rgb([ink, ink, ink]));
            } else if value < SHADOW_THRESHOLD && has_solid_neighbor(&image, x, y, 1) {
                let ink = ((value as f32) * 0.98).round().clamp(210.0, 238.0) as u8;
                cleaned.put_pixel(x, y, Rgb([ink, ink, ink]));
            }
        }
    }

    cleaned.save(output).map_err(std::io::Error::other)?;
    Ok(())
}

fn has_solid_neighbor(
    image: &ImageBuffer<printpdf::image_crate::Luma<u8>, Vec<u8>>,
    x: u32,
    y: u32,
    radius: u32,
) -> bool {
    let (width, height) = image.dimensions();
    let x_start = x.saturating_sub(radius);
    let y_start = y.saturating_sub(radius);
    let x_end = (x + radius).min(width - 1);
    let y_end = (y + radius).min(height - 1);

    for yy in y_start..=y_end {
        for xx in x_start..=x_end {
            if xx == x && yy == y {
                continue;
            }
            if image.get_pixel(xx, yy).0[0] < SOLID_INK_THRESHOLD {
                return true;
            }
        }
    }
    false
}
