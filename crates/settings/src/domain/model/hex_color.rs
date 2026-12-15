use std::fmt;

use serde::{Deserialize, Serialize};

/// A color as `#rrggbb` or `#rrggbbaa`, lowercase. Accepts `#rgb`, `rgb`, `rrggbb` and
/// `rrggbbaa` with or without `#`, and normalizes them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct HexColor(String);

impl HexColor {
    pub fn parse(text: &str) -> Result<Self, String> {
        let digits = text.trim();
        let digits = digits.strip_prefix('#').unwrap_or(digits);
        if !digits.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(format!("`{text}` is not a hex color (#rrggbb)"));
        }
        let digits = digits.to_ascii_lowercase();
        match digits.len() {
            3 => Ok(Self(digits.chars().fold(
                String::from("#"),
                |mut color, digit| {
                    color.push(digit);
                    color.push(digit);
                    color
                },
            ))),
            6 | 8 => Ok(Self(format!("#{digits}"))),
            _ => Err(format!("`{text}` is not a hex color (#rrggbb)")),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for HexColor {
    type Error = String;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Self::parse(&text)
    }
}

impl From<HexColor> for String {
    fn from(color: HexColor) -> Self {
        color.0
    }
}

impl fmt::Display for HexColor {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_hex_form_is_normalized() {
        assert_eq!(
            HexColor::parse("#282C34").map(String::from),
            Ok("#282c34".to_owned())
        );
        assert_eq!(
            HexColor::parse("282c34").map(String::from),
            Ok("#282c34".to_owned())
        );
        assert_eq!(
            HexColor::parse("#fff").map(String::from),
            Ok("#ffffff".to_owned())
        );
        assert_eq!(
            HexColor::parse("#ffffff33").map(String::from),
            Ok("#ffffff33".to_owned())
        );
    }

    #[test]
    fn names_and_bad_lengths_are_not_colors() {
        assert!(HexColor::parse("red").is_err());
        assert!(HexColor::parse("#12345").is_err());
        assert!(HexColor::parse("").is_err());
        assert!(HexColor::parse("#gggggg").is_err());
    }

    #[test]
    fn it_is_stored_as_a_plain_string() {
        let color = HexColor::parse("#ABCDEF").expect("color");
        assert_eq!(
            serde_json::to_value(&color).expect("json"),
            serde_json::json!("#abcdef")
        );
        assert!(serde_json::from_value::<HexColor>(serde_json::json!("nope")).is_err());
    }
}
