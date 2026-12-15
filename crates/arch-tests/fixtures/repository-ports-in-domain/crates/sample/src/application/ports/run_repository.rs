// Offender: a repository port outside `domain/repositories`.
pub trait RunRepository: Send + Sync {
    fn save(&self);
}
