use resvg::tiny_skia::Pixmap;

const INV_255: f32 = 1.0 / 255.0;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rgb {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellSample {
    pub luminance: f32,
    pub color: Rgb,
}

pub fn sample_grid(pixmap: &Pixmap, width: u16, height: u16) -> Vec<CellSample> {
    let width_usize = usize::from(width);
    let height_usize = usize::from(height);
    let mut grid = Vec::with_capacity(width_usize * height_usize);

    let pixels = pixmap.data();
    let row_stride = pixmap.width() as usize * 4;
    let pixel_width = pixmap.width() as usize;
    let pixel_height = pixmap.height() as usize;

    for cy in 0..height_usize {
        let y0 = cy * pixel_height / height_usize;
        let y1 = ((cy + 1) * pixel_height / height_usize).max(y0 + 1);

        for cx in 0..width_usize {
            let x0 = cx * pixel_width / width_usize;
            let x1 = ((cx + 1) * pixel_width / width_usize).max(x0 + 1);

            let mut luminance_sum = 0.0f32;
            let mut red_sum = 0.0f32;
            let mut green_sum = 0.0f32;
            let mut blue_sum = 0.0f32;
            let mut alpha_sum = 0.0f32;
            let mut sample_count = 0usize;

            for y in y0..y1.min(pixel_height) {
                let row = &pixels[y * row_stride..(y + 1) * row_stride];
                for rgba in row[x0 * 4..x1.min(pixel_width) * 4].chunks_exact(4) {
                    let r = srgb_to_linear(rgba[0] as f32 * INV_255);
                    let g = srgb_to_linear(rgba[1] as f32 * INV_255);
                    let b = srgb_to_linear(rgba[2] as f32 * INV_255);
                    let alpha = rgba[3] as f32 * INV_255;

                    let premultiplied_r = r * alpha;
                    let premultiplied_g = g * alpha;
                    let premultiplied_b = b * alpha;

                    luminance_sum += 0.2126 * premultiplied_r
                        + 0.7152 * premultiplied_g
                        + 0.0722 * premultiplied_b;
                    red_sum += premultiplied_r;
                    green_sum += premultiplied_g;
                    blue_sum += premultiplied_b;
                    alpha_sum += alpha;
                    sample_count += 1;
                }
            }

            let luminance = if sample_count == 0 {
                0.0
            } else {
                linear_to_srgb((luminance_sum / sample_count as f32).clamp(0.0, 1.0))
            };
            let color = if alpha_sum <= f32::EPSILON {
                Rgb {
                    red: 0,
                    green: 0,
                    blue: 0,
                }
            } else {
                Rgb {
                    red: linear_channel_to_u8(red_sum / alpha_sum),
                    green: linear_channel_to_u8(green_sum / alpha_sum),
                    blue: linear_channel_to_u8(blue_sum / alpha_sum),
                }
            };

            grid.push(CellSample {
                luminance: luminance.clamp(0.0, 1.0),
                color,
            });
        }
    }

    grid
}

fn linear_channel_to_u8(channel: f32) -> u8 {
    (linear_to_srgb(channel.clamp(0.0, 1.0)) * 255.0)
        .round()
        .clamp(0.0, 255.0) as u8
}

fn srgb_to_linear(channel: f32) -> f32 {
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(channel: f32) -> f32 {
    if channel <= 0.003_130_8 {
        channel * 12.92
    } else {
        1.055 * channel.powf(1.0 / 2.4) - 0.055
    }
}
