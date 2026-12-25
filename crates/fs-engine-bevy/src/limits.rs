//! The limits of the engine: data under code ceilings.
//!
//! Pattern: Value object with a checked constructor (stricter yes, weaker never).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_scene::{EXTENT_CODE_CEILING, SceneBounds, SceneCode, SceneRefusal, refuse};

/// The ceiling of the bytes of one frame texture in the code (4 bytes per pixel).
pub const TEXTURE_BYTES_CODE_CEILING: u64 = 1 << 30;

/// What the engine accepts: the tree bounds of the contract, the largest frame and the largest texture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EngineLimits {
    scene: SceneBounds,
    max_width: u32,
    max_height: u32,
    max_texture_bytes: u64,
}

impl EngineLimits {
    /// Limits from data.
    ///
    /// # Errors
    /// `bounds-bad` (with `field`, `value`, `ceiling`) when a size is 0 or above its code ceiling.
    pub fn new(
        scene: SceneBounds,
        max_width: u32,
        max_height: u32,
        max_texture_bytes: u64,
    ) -> Result<Self, SceneRefusal> {
        for (field, value) in [("width", max_width), ("height", max_height)] {
            if value == 0 || value > EXTENT_CODE_CEILING {
                return Err(bad(field, u64::from(value), u64::from(EXTENT_CODE_CEILING)));
            }
        }
        if max_texture_bytes == 0 || max_texture_bytes > TEXTURE_BYTES_CODE_CEILING {
            return Err(bad(
                "texture-bytes",
                max_texture_bytes,
                TEXTURE_BYTES_CODE_CEILING,
            ));
        }
        Ok(Self {
            scene,
            max_width,
            max_height,
            max_texture_bytes,
        })
    }

    /// The tree bounds handed to `Scene::check_with`.
    #[must_use]
    pub fn scene(&self) -> &SceneBounds {
        &self.scene
    }

    /// The largest frame width.
    #[must_use]
    pub fn max_width(&self) -> u32 {
        self.max_width
    }

    /// The largest frame height.
    #[must_use]
    pub fn max_height(&self) -> u32 {
        self.max_height
    }

    /// The largest texture in bytes.
    #[must_use]
    pub fn max_texture_bytes(&self) -> u64 {
        self.max_texture_bytes
    }

    /// Whether a frame of this size fits: not empty, within both sides and within the texture bytes.
    #[must_use]
    pub fn admits(&self, width: u32, height: u32) -> bool {
        width > 0
            && height > 0
            && width <= self.max_width
            && height <= self.max_height
            && u64::from(width) * u64::from(height) * 4 <= self.max_texture_bytes
    }
}

impl Default for EngineLimits {
    /// The default: the code ceilings of the contract for the tree, 4096 by 4096 pixels and 64 MiB of texture.
    fn default() -> Self {
        Self {
            scene: SceneBounds::default(),
            max_width: 4096,
            max_height: 4096,
            max_texture_bytes: 64 << 20,
        }
    }
}

fn bad(field: &str, value: u64, ceiling: u64) -> SceneRefusal {
    refuse(SceneCode::BoundsBad)
        .with_text("field", field)
        .with_number("value", value)
        .with_number("ceiling", ceiling)
}
