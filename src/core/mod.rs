//! Core traits and types for NDR serialization/deserialization
//!
//! This module defines the fundamental traits that all NDR types must implement,
//! and re-exports the cursor and context types.

pub mod cursor;

use crate::error::NdrResult;

pub use cursor::{NdrCursor, NdrReadCursor, NdrWriteCursor, DEFAULT_MAX_COLLECTION_COUNT};

/// Core serialization trait for NDR types
///
/// Any type that can be serialized to NDR format must implement this trait.
/// The implementation should write the type's representation to the cursor
/// following NDR alignment and data representation rules.
pub trait NdrSerialize {
    /// Serializes the value to the NDR byte stream
    ///
    /// # Arguments
    /// * `cursor` - The cursor maintaining position and context
    ///
    /// # Returns
    /// `Ok(())` on success, `Err` with error message on failure
    fn serialize(&self, cursor: &mut NdrCursor) -> NdrResult<()>;
}

/// Core deserialization trait for NDR types
///
/// Any type that can be deserialized from NDR format must implement this trait.
/// The implementation should read the type's representation from the cursor
/// following NDR alignment and data representation rules.
pub trait NdrDeserialize: Sized {
    /// Deserializes a value from the NDR byte stream
    ///
    /// # Arguments
    /// * `cursor` - The cursor maintaining position and context
    ///
    /// # Returns
    /// `Ok(Self)` on success, `Err` with error message on failure
    fn deserialize(cursor: &mut NdrCursor) -> NdrResult<Self>;
}

// Re-export primitive implementation modules
pub mod primitive_impls {
    // These will be filled as we implement them
    // pub use crate::primitives::boolean::*;
    // pub use crate::primitives::integer::*;
    // pub use crate::primitives::char::*;
    // pub use crate::primitives::float::*;
}
