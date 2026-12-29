use std::io::Cursor;

use anyhow::{Context, Result};
use image::RgbImage;
use image::codecs::png::{CompressionType, FilterType as PngFilter, PngEncoder};
use image::imageops::{self, FilterType};

/// Telegram requires one side of a sticker to be exactly this long, in pixels.
const STICKER_WIDTH: u32 = 512;

/// Scales the frame to the Telegram sticker size and encodes it as PNG.
pub fn encode_sticker(frame: &RgbImage) -> Result<Vec<u8>> {
    let height = (frame.height() * STICKER_WIDTH).div_ceil(frame.width());
    let sticker = imageops::resize(frame, STICKER_WIDTH, height, FilterType::CatmullRom);
    let mut png = Cursor::new(Vec::new());
    sticker
        .write_with_encoder(PngEncoder::new_with_quality(
            &mut png,
            CompressionType::Best,
            PngFilter::Adaptive,
        ))
        .context("cannot encode the sticker")?;
    Ok(png.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::picture::render;

    #[test]
    fn sticker_meets_telegram_limits() {
        let png = encode_sticker(&render(40_867_328_461_903).unwrap()).unwrap();
        assert!(png.len() <= 512 * 1024, "sticker takes {} bytes", png.len());
        let sticker = image::load_from_memory(&png).unwrap();
        assert_eq!((sticker.width(), sticker.height()), (512, 287));
    }
}
