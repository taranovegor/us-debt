mod amount;
mod coverage;
mod glyph;
mod sticker;

use std::io::Cursor;

use anyhow::{Context, Result};
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ImageFormat, RgbImage};

pub use sticker::encode_sticker;

const TEMPLATE: &[u8] = include_bytes!("../../assets/template.png");

// The constants below come from fitting the drawn amount to the broadcast frame.
// Blur radii are in template pixels.
const FILL_BLUR: f32 = 0.64;
const FILL_GAIN: f32 = 1.062;
const GLOW_BLUR: f32 = 2.181;
const GLOW_GAIN: f32 = 3.136;
const GLOW_COLOR: [f32; 3] = [255.0, 201.1, 201.3];
const SHADE_BLUR: f32 = 2.941;
const SHADE_POWER: f32 = 0.495;
const EDGE_COLOR: [f32; 3] = [41.2, 126.1, 141.3];
const CENTER_COLOR: [f32; 3] = [238.0, 44.4, 42.1];

/// Draws the amount, in whole dollars, on the news frame.
pub fn render(amount: u64) -> Result<RgbImage> {
    let mut frame = image::load_from_memory_with_format(TEMPLATE, ImageFormat::Png)
        .context("cannot decode the template")?
        .into_rgb8();
    let coverage = amount::draw(amount, frame.width(), frame.height())?;
    let fill = coverage.blur(FILL_BLUR);
    let glow = coverage.blur(GLOW_BLUR);
    let shade = coverage.blur(SHADE_BLUR);

    for (index, pixel) in frame.pixels_mut().enumerate() {
        let glow = (glow.values[index] * GLOW_GAIN).min(1.0);
        let fill = (fill.values[index] * FILL_GAIN).min(1.0);
        let shade = shade.values[index].clamp(0.0, 1.0).powf(SHADE_POWER);
        for (channel, value) in pixel.0.iter_mut().enumerate() {
            let ink = mix(EDGE_COLOR[channel], CENTER_COLOR[channel], shade);
            let background = mix(f32::from(*value), GLOW_COLOR[channel], glow);
            *value = mix(background, ink, fill).round() as u8;
        }
    }
    Ok(frame)
}

pub fn encode_png(picture: &RgbImage) -> Result<Vec<u8>> {
    let mut png = Cursor::new(Vec::new());
    picture
        .write_with_encoder(PngEncoder::new_with_quality(
            &mut png,
            CompressionType::Best,
            FilterType::Adaptive,
        ))
        .context("cannot encode the picture")?;
    Ok(png.into_inner())
}

fn mix(from: f32, to: f32, share: f32) -> f32 {
    from + (to - from) * share
}

#[cfg(test)]
mod tests {
    use super::*;

    const BROADCAST: &[u8] = include_bytes!("../../tests/fixtures/broadcast.png");

    #[test]
    fn matches_broadcast_frame() {
        let expected = image::load_from_memory(BROADCAST).unwrap().into_rgb8();
        let actual = render(19_252_128_609_992).unwrap();
        assert_eq!(actual.dimensions(), expected.dimensions());

        let (left, top, width, height) = (100, 146, 398, 41);
        let squares: f64 = (top..top + height)
            .flat_map(|y| (left..left + width).map(move |x| (x, y)))
            .flat_map(|(x, y)| {
                let pair = (actual.get_pixel(x, y).0, expected.get_pixel(x, y).0);
                (0..3).map(move |c| (f64::from(pair.0[c]) - f64::from(pair.1[c])).powi(2))
            })
            .sum();
        let error = (squares / f64::from(width * height * 3)).sqrt();
        assert!(error < 11.0, "root mean square error is {error}");
    }
}
