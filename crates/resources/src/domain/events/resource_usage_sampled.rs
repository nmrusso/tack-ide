use crate::domain::model::resource_usage::ResourceUsage;

/// A sample was taken for whoever watches (the button's total or the popover).
#[derive(Debug, Clone, PartialEq)]
pub struct ResourceUsageSampled {
    pub usage: ResourceUsage,
}
