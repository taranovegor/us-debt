use anyhow::{Context, Result};
use tiny_skia::{FillRule, Mask, Path, Transform};

/// Share of each pixel covered by ink, from 0 to 1, row by row.
pub struct Coverage {
    pub width: usize,
    height: usize,
    pub values: Vec<f32>,
}

impl Coverage {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            values: vec![0.0; width * height],
        }
    }

    pub fn add(&mut self, path: &Path, opacity: f32) -> Result<()> {
        let mut mask = Mask::new(self.width as u32, self.height as u32)
            .context("cannot allocate the text mask")?;
        mask.fill_path(path, FillRule::Winding, true, Transform::identity());
        for (value, covered) in self.values.iter_mut().zip(mask.data()) {
            *value = (*value + f32::from(*covered) / 255.0 * opacity).min(1.0);
        }
        Ok(())
    }

    /// Gaussian blur, sigma in pixels.
    pub fn blur(&self, sigma: f32) -> Self {
        let radius = (sigma * 4.0).ceil() as usize;
        let weights: Vec<f32> = (0..=2 * radius)
            .map(|index| {
                let distance = index as f32 - radius as f32;
                (-distance * distance / (2.0 * sigma * sigma)).exp()
            })
            .collect();
        let total: f32 = weights.iter().sum();
        let convolve = |values: &[f32], position: usize, length: usize, stride: usize| -> f32 {
            weights
                .iter()
                .enumerate()
                .filter_map(|(index, weight)| {
                    let source = (position + index).checked_sub(radius)?;
                    (source < length).then(|| values[source * stride] * weight / total)
                })
                .sum()
        };

        let mut rows = Self::new(self.width, self.height);
        let mut result = Self::new(self.width, self.height);
        for y in 0..self.height {
            for x in 0..self.width {
                rows.values[y * self.width + x] =
                    convolve(&self.values[y * self.width..], x, self.width, 1);
            }
        }
        for y in 0..self.height {
            for x in 0..self.width {
                result.values[y * self.width + x] =
                    convolve(&rows.values[x..], y, self.height, self.width);
            }
        }
        result
    }
}
