//! The colors and sizes of the first look: a default as data until the look names are resolved from the look layers.
//!
//! Pattern: Value object (a default the host replaces).
//!
//! Written with AI help (Claude Sonnet 5.5).

/// A color of four bytes (red, green, blue, alpha) in sRGB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgba(pub [u8; 4]);

/// The colors and the text size the engine draws with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    /// The area of a client block.
    pub area: Rgba,
    /// The text of a client block.
    pub text: Rgba,
    /// The head row of a grid.
    pub head: Rgba,
    /// A selected row of a grid.
    pub selected: Rgba,
    /// The input box of a form field.
    pub input: Rgba,
    /// A hovered row of a grid.
    pub hover: Rgba,
    /// The bar of the row under the keyboard.
    pub focus: Rgba,
    /// A refused value of a form field: the border of its box and the text of the refusal.
    pub problem: Rgba,
    /// A value shown as a link (display form): the color of its text and of its underline.
    pub link: Rgba,
    /// The caret of the focused form field: an engine default until the palette comes from the theme default look (the look token `caret`;
    /// CHECKLIST card 34).
    pub caret: Rgba,
    /// The highlight of the selected text of the focused form field: an engine default until the palette comes from the theme default look
    /// (the look token `selection`; CHECKLIST card 34), drawn below the text.
    pub selection: Rgba,
    /// The tile shown while a picture is unknown.
    pub placeholder: Rgba,
    /// The trusted layer (frame, prompt).
    pub trusted: Rgba,
    /// The text of the trusted layer.
    pub trusted_text: Rgba,
    /// The AI mark.
    pub ai_mark: Rgba,
    /// The text size in pixels.
    pub text_size: f32,
}

impl Default for Palette {
    fn default() -> Self {
        Self {
            area: Rgba([0x2b, 0x2f, 0x3a, 0xff]),
            text: Rgba([0xee, 0xee, 0xee, 0xff]),
            head: Rgba([0x3a, 0x40, 0x4f, 0xff]),
            selected: Rgba([0x2f, 0x4f, 0x7f, 0xff]),
            input: Rgba([0x1b, 0x1e, 0x26, 0xff]),
            hover: Rgba([0x35, 0x3b, 0x4a, 0xff]),
            focus: Rgba([0xf2, 0xb7, 0x05, 0xff]),
            problem: Rgba([0xd9, 0x4c, 0x3d, 0xff]),
            link: Rgba([0x6c, 0xb4, 0xff, 0xff]),
            caret: Rgba([0xff, 0xff, 0xff, 0xff]),
            selection: Rgba([0x2f, 0x4f, 0x7f, 0xff]),
            placeholder: Rgba([0x80, 0x80, 0x80, 0xff]),
            trusted: Rgba([0x0b, 0x5c, 0xad, 0xff]),
            trusted_text: Rgba([0xff, 0xff, 0xff, 0xff]),
            ai_mark: Rgba([0xf2, 0xb7, 0x05, 0xff]),
            text_size: 14.0,
        }
    }
}
