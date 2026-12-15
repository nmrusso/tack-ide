/// What a click or drag in a preview marks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickMode {
    /// Hover highlights an element, a click marks it.
    Element,
    /// A drag marks a region.
    Region,
}
