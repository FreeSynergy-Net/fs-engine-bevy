//! Pictures: the scene holds only a picture name; a source answers the pixels. The engine never invents pixels.
//!
//! Pattern: Port (a trait; the default answers nothing).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_scene::PictureName;

/// A picture as raw pixels: four bytes per pixel (red, green, blue, alpha), row by row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bitmap {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl Bitmap {
    /// A bitmap, or `None` when the bytes do not match `width * height * 4` or a side is 0.
    #[must_use]
    pub fn new(width: u32, height: u32, pixels: Vec<u8>) -> Option<Self> {
        let expected = u64::from(width) * u64::from(height) * 4;
        (width > 0 && height > 0 && pixels.len() as u64 == expected).then_some(Self {
            width,
            height,
            pixels,
        })
    }

    /// The width in pixels.
    #[must_use]
    pub fn width(&self) -> u32 {
        self.width
    }

    /// The height in pixels.
    #[must_use]
    pub fn height(&self) -> u32 {
        self.height
    }

    /// The pixel bytes.
    #[must_use]
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }
}

/// Where the engine gets the pixels of a named picture.
pub trait PictureSource: Send + Sync {
    /// The pixels of a picture, or `None` when the name is unknown (the engine then draws a placeholder tile).
    fn resolve(&self, name: &PictureName) -> Option<Bitmap>;
}

/// A source that knows no picture.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoPictures;

impl PictureSource for NoPictures {
    fn resolve(&self, _name: &PictureName) -> Option<Bitmap> {
        None
    }
}
