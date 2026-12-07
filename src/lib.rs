#![forbid(unsafe_code)]
//! Craft typography and modular type-scale engine for SigmaOS.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum FontError {
    #[error("invalid font weight {0}; expected 100..=900")]
    InvalidWeight(u16),
    #[error("base font size must be positive")]
    InvalidBaseSize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FontSpec {
    pub family: String,
    pub weight: u16,
    pub italic: bool,
}

impl FontSpec {
    pub fn new(family: impl Into<String>, weight: u16, italic: bool) -> Result<Self, FontError> {
        if !(100..=900).contains(&weight) || !weight.is_multiple_of(100) {
            return Err(FontError::InvalidWeight(weight));
        }
        Ok(Self {
            family: family.into(),
            weight,
            italic,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypeScale {
    pub base_px: f32,
    pub ratio: f32,
}

impl TypeScale {
    pub fn new(base_px: f32, ratio: f32) -> Result<Self, FontError> {
        if base_px <= 0.0 || ratio <= 1.0 {
            return Err(FontError::InvalidBaseSize);
        }
        Ok(Self { base_px, ratio })
    }

    pub fn step_px(&self, step: i32) -> f32 {
        self.base_px * self.ratio.powi(step)
    }

    pub fn to_css(&self) -> String {
        format!(
            ":root {{\n  --text-sm: {:.2}px;\n  --text-base: {:.2}px;\n  --text-lg: {:.2}px;\n  --text-xl: {:.2}px;\n}}\n",
            self.step_px(-1),
            self.step_px(0),
            self.step_px(1),
            self.step_px(2)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_font_spec_and_type_scale_css_aaa() {
        // Arrange
        let spec = FontSpec::new("Inter", 600, false).unwrap();
        let scale = TypeScale::new(16.0, 1.25).unwrap();

        // Act
        let css = scale.to_css();

        // Assert
        assert_eq!(spec.weight, 600);
        assert!(css.contains("--text-base: 16.00px;"));
        assert!(css.contains("--text-lg: 20.00px;"));
    }

    #[test]
    fn test_invalid_weight_fails_fast_aaa() {
        // Arrange & Act
        let res = FontSpec::new("Mono", 550, false);

        // Assert
        assert_eq!(res, Err(FontError::InvalidWeight(550)));
    }
}
