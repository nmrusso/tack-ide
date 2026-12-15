use crate::domain::types::run_error::RunError;

/// A rectangle in logical (CSS) pixels: where a preview sits in the window, or a region of a
/// page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PreviewRect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl PreviewRect {
    pub const MAX: f64 = 100_000.0;

    /// Finite, within ±100000, with a size from 0 to 100000.
    ///
    /// # Errors
    ///
    /// `InvalidPick` for anything else.
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Result<Self, RunError> {
        let in_range = |value: f64| value.is_finite() && value.abs() <= Self::MAX;
        if [x, y, width, height].into_iter().all(in_range) && width >= 0.0 && height >= 0.0 {
            Ok(Self {
                x,
                y,
                width,
                height,
            })
        } else {
            Err(RunError::InvalidPick(format!(
                "not a rectangle: {x},{y} {width}×{height}"
            )))
        }
    }

    /// Covers no pixel.
    pub fn is_empty(&self) -> bool {
        self.width < 1.0 || self.height < 1.0
    }

    /// In device pixels (`scale` per logical pixel), covering every pixel it touches:
    /// `(x, y, width, height)`, clamped at the origin.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "bounded by `MAX` × a sane scale: within `i32` (`as` saturates anyway)"
    )]
    pub fn to_device(&self, scale: f64) -> (i32, i32, i32, i32) {
        let left = (self.x * scale).floor().max(0.0);
        let top = (self.y * scale).floor().max(0.0);
        let right = ((self.x + self.width) * scale).ceil().max(left);
        let bottom = ((self.y + self.height) * scale).ceil().max(top);
        (
            left as i32,
            top as i32,
            (right - left) as i32,
            (bottom - top) as i32,
        )
    }

    pub fn x(&self) -> f64 {
        self.x
    }

    pub fn y(&self) -> f64 {
        self.y
    }

    pub fn width(&self) -> f64 {
        self.width
    }

    pub fn height(&self) -> f64 {
        self.height
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rectangle_is_finite_and_bounded() {
        assert!(PreviewRect::new(0.0, 0.0, 10.0, 10.0).is_ok());
        assert!(PreviewRect::new(f64::NAN, 0.0, 1.0, 1.0).is_err());
        assert!(PreviewRect::new(0.0, 0.0, -1.0, 1.0).is_err());
        assert!(PreviewRect::new(0.0, 0.0, 1e9, 1.0).is_err());
        assert!(PreviewRect::new(0.0, 0.0, 0.5, 10.0).unwrap().is_empty());
    }

    #[test]
    fn device_pixels_cover_every_pixel_it_touches() {
        let rect = PreviewRect::new(10.5, 20.25, 100.0, 30.5).unwrap();
        assert_eq!(rect.to_device(1.0), (10, 20, 101, 31));
        assert_eq!(rect.to_device(2.0), (21, 40, 200, 62));
        assert_eq!(
            PreviewRect::new(-5.0, -5.0, 10.0, 10.0)
                .unwrap()
                .to_device(1.0),
            (0, 0, 5, 5)
        );
    }
}
