//! Type-safe data models for the Runpod REST API v2.
//!
//! The types in this module are generated from the v2 OpenAPI document
//! (`openapi.json`) by `codegen/gen.py`.

mod v2;

pub use v2::*;

/// Serde helper for `Option<Option<T>>` fields: a missing field is `None`,
/// an explicit `null` is `Some(None)`. Used where an update can clear a value.
pub(crate) mod double_option {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub(crate) fn serialize<T: Serialize, S: Serializer>(
        value: &Option<Option<T>>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match value {
            Some(inner) => inner.serialize(serializer),
            None => serializer.serialize_none(),
        }
    }

    pub(crate) fn deserialize<'de, T: Deserialize<'de>, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<Option<T>>, D::Error> {
        Option::<T>::deserialize(deserializer).map(Some)
    }
}
