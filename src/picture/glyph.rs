use anyhow::{Context, Result};
use tiny_skia::{Path, PathBuilder};
use ttf_parser::{Face, OutlineBuilder};

// The constants below come from fitting the drawn amount to the broadcast frame.
// Lengths and positions are in template pixels.
const TEXT_BASELINE: f32 = 178.35;
const FONT_SIZE: f32 = 36.6;
const LETTER_SPACING: f32 = 1.628;
/// Lines lean towards this column, by this share of their distance per pixel of height.
const PERSPECTIVE_CENTER: f32 = 325.928;
const PERSPECTIVE_LEAN: f32 = 0.00075;

/// Returns the distance to the next glyph in template pixels, letter spacing included.
pub fn advance(face: &Face, character: char) -> Result<f32> {
    let units = face
        .glyph_index(character)
        .and_then(|glyph| face.glyph_hor_advance(glyph))
        .with_context(|| format!("the font has no width for {character:?}"))?;
    Ok(f32::from(units) / f32::from(face.units_per_em()) * FONT_SIZE + LETTER_SPACING)
}

/// Returns the glyph outline in template pixels.
pub fn path(face: &Face, character: char, left: f32, squeeze: f32) -> Result<Path> {
    let scale = FONT_SIZE / f32::from(face.units_per_em());
    let mut outline = PerspectiveOutline {
        path: PathBuilder::new(),
        left,
        scale_x: scale * squeeze,
        scale_y: scale,
    };
    face.glyph_index(character)
        .and_then(|glyph| face.outline_glyph(glyph, &mut outline))
        .with_context(|| format!("the font has no outline for {character:?}"))?;
    outline
        .path
        .finish()
        .with_context(|| format!("the outline of {character:?} is empty"))
}

/// Places a glyph on the text line and leans it towards the centre of the panel.
struct PerspectiveOutline {
    path: PathBuilder,
    left: f32,
    scale_x: f32,
    scale_y: f32,
}

impl PerspectiveOutline {
    fn project(&self, x: f32, y: f32) -> (f32, f32) {
        let x = self.left + x * self.scale_x;
        let y = y * self.scale_y;
        let lean = 1.0 - PERSPECTIVE_LEAN * y;
        (
            PERSPECTIVE_CENTER + (x - PERSPECTIVE_CENTER) * lean,
            TEXT_BASELINE - y,
        )
    }
}

impl OutlineBuilder for PerspectiveOutline {
    fn move_to(&mut self, x: f32, y: f32) {
        let (x, y) = self.project(x, y);
        self.path.move_to(x, y);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let (x, y) = self.project(x, y);
        self.path.line_to(x, y);
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (x1, y1) = self.project(x1, y1);
        let (x, y) = self.project(x, y);
        self.path.quad_to(x1, y1, x, y);
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (x1, y1) = self.project(x1, y1);
        let (x2, y2) = self.project(x2, y2);
        let (x, y) = self.project(x, y);
        self.path.cubic_to(x1, y1, x2, y2, x, y);
    }

    fn close(&mut self) {
        self.path.close();
    }
}
