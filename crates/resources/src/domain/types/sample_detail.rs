/// How much a sample measures: only the app's totals (the button's label, sampled in the
/// background) or every session, terminal and the app with their top processes (the popover).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SampleDetail {
    Totals,
    Full,
}
