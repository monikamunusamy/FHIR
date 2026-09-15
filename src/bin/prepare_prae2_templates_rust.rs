use printpdf::image_crate::{ImageBuffer, Rgb, io::Reader as ImageReader};
use std::fs;
use std::path::Path;

const SOURCE_DIR: &str = "rendered_forms/prae2_reference_previews";
const OUTPUT_DIR: &str = "templates/prae2_page_previews";
const SOLID_INK_THRESHOLD: u8 = 162;
const EDGE_INK_THRESHOLD: u8 = 214;

#[derive(Clone, Copy)]
struct Rect {
    x0: u32,
    y0: u32,
    x1: u32,
    y1: u32,
}

impl Rect {
    fn contains(&self, x: u32, y: u32) -> bool {
        x >= self.x0 && x < self.x1 && y >= self.y0 && y < self.y1
    }
}

fn main() -> std::io::Result<()> {
    fs::create_dir_all(OUTPUT_DIR)?;
    for page in 1..=5 {
        let input = Path::new(SOURCE_DIR).join(format!("template_page_{page}.png"));
        let output = Path::new(OUTPUT_DIR).join(format!("page_{page}.png"));
        clean_and_anonymize_page(page, &input, &output)?;
        println!(
            "prepared Prae2 template {} -> {}",
            input.display(),
            output.display()
        );
    }
    Ok(())
}

fn clean_and_anonymize_page(page: usize, input: &Path, output: &Path) -> std::io::Result<()> {
    let image = ImageReader::open(input)
        .map_err(std::io::Error::other)?
        .decode()
        .map_err(std::io::Error::other)?
        .to_luma8();
    let (width, height) = image.dimensions();
    let mut cleaned = ImageBuffer::from_pixel(width, height, Rgb([255_u8, 255_u8, 255_u8]));
    let redactions = redaction_rectangles(page);

    for y in 0..height {
        for x in 0..width {
            let value = image.get_pixel(x, y).0[0];
            let is_redacted = redactions.iter().any(|rect| rect.contains(x, y));

            if is_force_blank_pixel(page, x, y)
                && !(page == 2 && is_form_line_pixel(page, &image, x, y))
            {
                continue;
            } else if is_redacted {
                if is_form_line_pixel(page, &image, x, y) {
                    let ink = ((value as f32) * 0.88).round().clamp(0.0, 185.0) as u8;
                    cleaned.put_pixel(x, y, Rgb([ink, ink, ink]));
                }
            } else if value < SOLID_INK_THRESHOLD {
                let ink = ((value as f32) * 0.82).round().clamp(0.0, 150.0) as u8;
                cleaned.put_pixel(x, y, Rgb([ink, ink, ink]));
            } else if value < EDGE_INK_THRESHOLD && has_solid_neighbor(&image, x, y, 1) {
                let ink = ((value as f32) * 0.94).round().clamp(150.0, 210.0) as u8;
                cleaned.put_pixel(x, y, Rgb([ink, ink, ink]));
            }
        }
    }

    restore_minimal_lines(page, &mut cleaned);

    cleaned.save(output).map_err(std::io::Error::other)?;
    Ok(())
}

fn redaction_rectangles(page: usize) -> Vec<Rect> {
    match page {
        1 => vec![
            Rect {
                x0: 370,
                y0: 0,
                x1: 650,
                y1: 112,
            }, // scanned stamp
            Rect {
                x0: 850,
                y0: 215,
                x1: 1080,
                y1: 268,
            }, // original ID
            Rect {
                x0: 505,
                y0: 365,
                x1: 880,
                y1: 445,
            }, // original exam date
            Rect {
                x0: 505,
                y0: 420,
                x1: 930,
                y1: 640,
            }, // original patient text
            Rect {
                x0: 940,
                y0: 730,
                x1: 1065,
                y1: 1625,
            }, // original completion ticks
        ],
        2 => vec![
            Rect {
                x0: 555,
                y0: 210,
                x1: 720,
                y1: 245,
            }, // original ID
            Rect {
                x0: 300,
                y0: 230,
                x1: 1035,
                y1: 380,
            }, // name and date values
            Rect {
                x0: 398,
                y0: 500,
                x1: 675,
                y1: 880,
            }, // summary scores
            Rect {
                x0: 395,
                y0: 800,
                x1: 1148,
                y1: 1038,
            }, // PDQ table header, answer area, and old value fragments
            Rect {
                x0: 388,
                y0: 1040,
                x1: 1148,
                y1: 1132,
            }, // NMS row and note fragments
            Rect {
                x0: 388,
                y0: 1132,
                x1: 838,
                y1: 1682,
            }, // lower Med OFF/ON table values
        ],
        3 => vec![
            Rect {
                x0: 830,
                y0: 20,
                x1: 1080,
                y1: 155,
            },
            Rect {
                x0: 780,
                y0: 190,
                x1: 1110,
                y1: 520,
            },
            Rect {
                x0: 300,
                y0: 570,
                x1: 1120,
                y1: 1560,
            },
        ],
        4 => vec![
            Rect {
                x0: 760,
                y0: 40,
                x1: 1080,
                y1: 145,
            },
            Rect {
                x0: 675,
                y0: 380,
                x1: 890,
                y1: 665,
            },
            Rect {
                x0: 760,
                y0: 765,
                x1: 895,
                y1: 1245,
            },
        ],
        5 => vec![
            Rect {
                x0: 520,
                y0: 110,
                x1: 1075,
                y1: 198,
            }, // original patient/date
            Rect {
                x0: 925,
                y0: 415,
                x1: 1090,
                y1: 1045,
            }, // original FOG scores
        ],
        _ => Vec::new(),
    }
}

fn is_force_blank_pixel(page: usize, x: u32, y: u32) -> bool {
    match page {
        1 => Rect {
            x0: 505,
            y0: 420,
            x1: 930,
            y1: 640,
        }
        .contains(x, y),
        2 => [
            Rect {
                x0: 300,
                y0: 230,
                x1: 1035,
                y1: 380,
            },
            Rect {
                x0: 398,
                y0: 500,
                x1: 675,
                y1: 880,
            },
            Rect {
                x0: 395,
                y0: 800,
                x1: 1148,
                y1: 1132,
            },
            Rect {
                x0: 388,
                y0: 1132,
                x1: 838,
                y1: 1682,
            },
        ]
        .iter()
        .any(|rect| rect.contains(x, y)),
        _ => false,
    }
}

fn restore_minimal_lines(page: usize, image: &mut ImageBuffer<Rgb<u8>, Vec<u8>>) {
    if page == 1 {
        for y in [498, 528, 557, 586, 615] {
            draw_soft_horizontal_line(image, 515, 792, y);
        }
    }
}

fn draw_soft_horizontal_line(image: &mut ImageBuffer<Rgb<u8>, Vec<u8>>, x0: u32, x1: u32, y: u32) {
    let (width, height) = image.dimensions();
    if y >= height {
        return;
    }

    for x in x0.min(width)..x1.min(width) {
        image.put_pixel(x, y, Rgb([28, 28, 28]));
        if y + 1 < height && x % 7 != 0 {
            image.put_pixel(x, y + 1, Rgb([92, 92, 92]));
        }
    }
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

fn is_form_line_pixel(
    page: usize,
    image: &ImageBuffer<printpdf::image_crate::Luma<u8>, Vec<u8>>,
    x: u32,
    y: u32,
) -> bool {
    if image.get_pixel(x, y).0[0] >= EDGE_INK_THRESHOLD {
        return false;
    }

    let min_run = match page {
        2 | 3 => 74,
        _ => 34,
    };
    let max_thickness = match page {
        2 | 3 => 4,
        _ => 5,
    };
    let horizontal_line = horizontal_dark_run(image, x, y) >= min_run
        && vertical_thickness(image, x, y) <= max_thickness;
    let vertical_line = vertical_dark_run(image, x, y) >= min_run
        && horizontal_thickness(image, x, y) <= max_thickness;
    horizontal_line || vertical_line
}

fn horizontal_dark_run(
    image: &ImageBuffer<printpdf::image_crate::Luma<u8>, Vec<u8>>,
    x: u32,
    y: u32,
) -> u32 {
    let (width, _) = image.dimensions();
    let mut run = 1;
    let mut gaps = 0;

    for xx in (0..x).rev() {
        if image.get_pixel(xx, y).0[0] < EDGE_INK_THRESHOLD {
            run += 1;
            gaps = 0;
        } else {
            gaps += 1;
            if gaps > 2 {
                break;
            }
        }
        if run >= 140 {
            break;
        }
    }

    gaps = 0;
    for xx in (x + 1)..width {
        if image.get_pixel(xx, y).0[0] < EDGE_INK_THRESHOLD {
            run += 1;
            gaps = 0;
        } else {
            gaps += 1;
            if gaps > 2 {
                break;
            }
        }
        if run >= 140 {
            break;
        }
    }

    run
}

fn vertical_dark_run(
    image: &ImageBuffer<printpdf::image_crate::Luma<u8>, Vec<u8>>,
    x: u32,
    y: u32,
) -> u32 {
    let (_, height) = image.dimensions();
    let mut run = 1;
    let mut gaps = 0;

    for yy in (0..y).rev() {
        if image.get_pixel(x, yy).0[0] < EDGE_INK_THRESHOLD {
            run += 1;
            gaps = 0;
        } else {
            gaps += 1;
            if gaps > 2 {
                break;
            }
        }
        if run >= 140 {
            break;
        }
    }

    gaps = 0;
    for yy in (y + 1)..height {
        if image.get_pixel(x, yy).0[0] < EDGE_INK_THRESHOLD {
            run += 1;
            gaps = 0;
        } else {
            gaps += 1;
            if gaps > 2 {
                break;
            }
        }
        if run >= 140 {
            break;
        }
    }

    run
}

fn horizontal_thickness(
    image: &ImageBuffer<printpdf::image_crate::Luma<u8>, Vec<u8>>,
    x: u32,
    y: u32,
) -> u32 {
    let (width, _) = image.dimensions();
    let mut thickness = 1;

    for xx in (0..x).rev() {
        if x - xx > 10 || image.get_pixel(xx, y).0[0] >= EDGE_INK_THRESHOLD {
            break;
        }
        thickness += 1;
    }

    for xx in (x + 1)..width {
        if xx - x > 10 || image.get_pixel(xx, y).0[0] >= EDGE_INK_THRESHOLD {
            break;
        }
        thickness += 1;
    }

    thickness
}

fn vertical_thickness(
    image: &ImageBuffer<printpdf::image_crate::Luma<u8>, Vec<u8>>,
    x: u32,
    y: u32,
) -> u32 {
    let (_, height) = image.dimensions();
    let mut thickness = 1;

    for yy in (0..y).rev() {
        if y - yy > 10 || image.get_pixel(x, yy).0[0] >= EDGE_INK_THRESHOLD {
            break;
        }
        thickness += 1;
    }

    for yy in (y + 1)..height {
        if yy - y > 10 || image.get_pixel(x, yy).0[0] >= EDGE_INK_THRESHOLD {
            break;
        }
        thickness += 1;
    }

    thickness
}
