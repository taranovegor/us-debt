use anyhow::{Context, Result};
use ttf_parser::Face;

use super::coverage::Coverage;
use super::glyph;

const FONT: &[u8] = include_bytes!("../../assets/USDebtCounter-Bold.ttf");

// The constants below come from fitting the drawn amount to the broadcast frame.
// Lengths and positions are in template pixels.
const TEXT_LEFT: f32 = 104.6;
/// Widest amount that fits the panel: the dollar sign, 14 digits and 4 commas.
const MAX_TEXT_WIDTH: f32 = 387.1;

/// A digit caught halfway through a change on the rolling counter.
struct RollingDigit {
    /// Position counted from the last digit, which is 0.
    position: usize,
    /// Added to the real digit, modulo 10, to get the second visible one.
    offset: u32,
}

const ROLLING_DIGITS: [RollingDigit; 4] = [
    RollingDigit {
        position: 5,
        offset: 9,
    },
    RollingDigit {
        position: 4,
        offset: 9,
    },
    RollingDigit {
        position: 3,
        offset: 2,
    },
    RollingDigit {
        position: 2,
        offset: 2,
    },
];
/// In the broadcast frame both digits are equally strong, which makes most amounts unreadable.
const ROLLING_OPACITY: f32 = 0.8;
const SECOND_DIGIT_OPACITY: f32 = 0.3;

/// Draws the amount, in whole dollars, as ink coverage of a `width` by `height` picture.
pub fn draw(amount: u64, width: u32, height: u32) -> Result<Coverage> {
    let face = Face::parse(FONT, 0).context("cannot parse the font")?;
    let text = format!("${}", group_thousands(amount));
    let advances = text
        .chars()
        .map(|character| glyph::advance(&face, character))
        .collect::<Result<Vec<_>>>()?;
    let squeeze = (MAX_TEXT_WIDTH / advances.iter().sum::<f32>()).min(1.0);

    let mut coverage = Coverage::new(width as usize, height as usize);
    let mut left = TEXT_LEFT;
    let mut position = text.chars().filter(char::is_ascii_digit).count();
    for (character, advance) in text.chars().zip(advances) {
        let second = character.to_digit(10).and_then(|digit| {
            position -= 1;
            let rolling = ROLLING_DIGITS.iter().find(|r| r.position == position)?;
            char::from_digit((digit + rolling.offset) % 10, 10)
        });
        let path = glyph::path(&face, character, left, squeeze)?;
        if let Some(second) = second {
            coverage.add(&path, ROLLING_OPACITY)?;
            let second_path = glyph::path(&face, second, left, squeeze)?;
            coverage.add(&second_path, SECOND_DIGIT_OPACITY)?;
        } else {
            coverage.add(&path, 1.0)?;
        }
        left += advance * squeeze;
    }
    Ok(coverage)
}

fn group_thousands(amount: u64) -> String {
    let digits = amount.to_string();
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longer_amount_stays_on_panel() {
        let coverage = draw(888_888_888_888_888, 600, 336).unwrap();
        let rightmost = (0..coverage.values.len())
            .filter(|index| coverage.values[*index] > 0.0)
            .map(|index| index % coverage.width)
            .max();
        assert!(rightmost.unwrap() < 495);
    }

    #[test]
    fn groups_thousands() {
        assert_eq!(group_thousands(0), "0");
        assert_eq!(group_thousands(999), "999");
        assert_eq!(group_thousands(40_867_328), "40,867,328");
    }
}
