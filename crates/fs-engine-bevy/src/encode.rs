//! The frame encoder: PNG (lossless, for golden pictures). JPEG XL, the default format of the contract, is an open card.
//!
//! Pattern: Adapter around a foreign encoder (the `png` crate, never changed).
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::headless::RenderedPixels;

/// Encodes pixels as PNG; `None` when the pixel bytes do not match the size.
#[must_use]
pub fn encode_png(pixels: &RenderedPixels) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, pixels.width, pixels.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().ok()?;
    writer.write_image_data(&pixels.bytes).ok()?;
    writer.finish().ok()?;
    Some(bytes)
}
