use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::str::FromStr;

use uuid::Uuid;

use crate::errors::shared_error::SharedError;

/// Typed identifier: `Id<Session>` and `Id<Terminal>` never mix.
///
/// Backed by a UUID v7, so ids sort by creation time. Its text form (`Display` / `parse`) is the
/// one stored and sent to the UI. Modules alias it: `pub type ProjectId = Id<Project>;`.
pub struct Id<T> {
    value: Uuid,
    entity: PhantomData<fn() -> T>,
}

impl<T> Id<T> {
    /// A new, unique id.
    pub fn new() -> Self {
        Self::from_uuid(Uuid::now_v7())
    }

    /// Reads an id from its text form.
    ///
    /// # Errors
    ///
    /// `InvalidId` when `text` is not a UUID.
    pub fn parse(text: &str) -> Result<Self, SharedError> {
        Uuid::parse_str(text)
            .map(Self::from_uuid)
            .map_err(|_| SharedError::InvalidId {
                value: text.to_owned(),
            })
    }

    fn from_uuid(value: Uuid) -> Self {
        Self {
            value,
            entity: PhantomData,
        }
    }
}

impl<T> Default for Id<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Clone for Id<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Id<T> {}

impl<T> PartialEq for Id<T> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl<T> Eq for Id<T> {}

impl<T> PartialOrd for Id<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Ord for Id<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl<T> Hash for Id<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl<T> fmt::Debug for Id<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Id({})", self.value)
    }
}

impl<T> fmt::Display for Id<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.value.fmt(formatter)
    }
}

impl<T> FromStr for Id<T> {
    type Err = SharedError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::parse(text)
    }
}
