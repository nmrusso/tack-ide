use crate::domain::model::provider_model::ProviderModel;
use crate::domain::types::provider_kind::ProviderKind;

/// The models a provider's CLI recorded on this computer.
pub trait ModelCatalog: Send + Sync {
    /// The models the CLI of `kind` offers in its own list, in its order. Empty when it records
    /// none, or what it recorded cannot be used: never an error. Reads a local file at most; runs
    /// no CLI and uses no network.
    fn recorded_models(&self, kind: ProviderKind) -> Vec<ProviderModel>;
}
