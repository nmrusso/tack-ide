//! The fixed layers and sublayers of `docs/TECHNICAL.md` §3.3.

pub(crate) const DOMAIN: &str = "domain";
pub(crate) const APPLICATION: &str = "application";
pub(crate) const INFRASTRUCTURE: &str = "infrastructure";
pub(crate) const PRESENTATION: &str = "presentation";

pub(crate) const LAYERS: [(&str, &[&str]); 4] = [
    (
        DOMAIN,
        &["model", "repositories", "services", "types", "events"],
    ),
    (
        APPLICATION,
        &[
            "commands",
            "queries",
            "handlers",
            "services",
            "ports",
            "mappers",
            "validations",
        ],
    ),
    (
        INFRASTRUCTURE,
        &["repositories", "services", "mappers", "jobs"],
    ),
    (PRESENTATION, &["commands", "event_handlers", "gateways"]),
];

/// Files allowed directly in a module crate's `src/`.
pub(crate) const ROOT_FILES: [&str; 2] = ["lib.rs", "wiring.rs"];

pub(crate) const MOD_FILE: &str = "mod.rs";

/// The domain's sibling unit-test file: `domain/<sublayer>/<name>/tests.rs`.
pub(crate) const TESTS_FILE: &str = "tests.rs";

pub(crate) fn sublayers_of(layer: &str) -> Option<&'static [&'static str]> {
    LAYERS
        .iter()
        .find(|(name, _)| *name == layer)
        .map(|(_, sublayers)| *sublayers)
}

pub(crate) fn layer_names() -> String {
    LAYERS
        .iter()
        .map(|(name, _)| *name)
        .collect::<Vec<_>>()
        .join(", ")
}
