/// An optional input where blank means "not given" (`Some("  ")` → `None`), trimmed.
pub(crate) fn optional_text(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
}
