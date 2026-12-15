use crate::domain::model::preview_rect::PreviewRect;

/// An element marked in a preview, as its page described it (untrusted: every text is checked
/// and capped where it is read, `PickPayload`).
#[derive(Debug, Clone, PartialEq)]
pub struct PickedElement {
    /// A CSS selector that finds it (`main > button.primary:nth-of-type(2)`).
    pub selector: String,
    pub tag: String,
    pub element_id: Option<String>,
    pub classes: Vec<String>,
    /// Where it is in the page's viewport (CSS pixels).
    pub rect: PreviewRect,
    /// The start of its text.
    pub text: String,
    /// Where its source is, when the page's framework says (dev builds): `src/App.tsx:31:37`.
    pub source: Option<String>,
}

impl PickedElement {
    /// `W×H` in CSS pixels, rounded.
    pub fn size(&self) -> (u32, u32) {
        (round(self.rect.width()), round(self.rect.height()))
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a `PreviewRect` size is 0..=100000: `as` cannot truncate it"
)]
fn round(value: f64) -> u32 {
    value.round() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_size_is_rounded_css_pixels() {
        let element = PickedElement {
            selector: "button".to_owned(),
            tag: "button".to_owned(),
            element_id: None,
            classes: Vec::new(),
            rect: PreviewRect::new(1.0, 2.0, 120.4, 31.6).unwrap(),
            text: String::new(),
            source: None,
        };
        assert_eq!(element.size(), (120, 32));
    }
}
