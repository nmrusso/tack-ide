/// The two lines an Edit answer's code goes between. Unique per request (they carry a nonce),
/// so code that happens to contain marker-like text never cuts the answer short.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputMarkers {
    pub begin: String,
    pub end: String,
}

impl OutputMarkers {
    /// The markers for `nonce` (letters and digits).
    pub fn with_nonce(nonce: &str) -> Self {
        Self {
            begin: format!("<<<TACK-CODE-BEGIN-{nonce}>>>"),
            end: format!("<<<TACK-CODE-END-{nonce}>>>"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markers_carry_the_nonce_and_differ() {
        let markers = OutputMarkers::with_nonce("a1b2");
        assert_eq!(markers.begin, "<<<TACK-CODE-BEGIN-a1b2>>>");
        assert_eq!(markers.end, "<<<TACK-CODE-END-a1b2>>>");
    }
}
