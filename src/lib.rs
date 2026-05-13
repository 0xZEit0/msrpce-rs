//! # NDR-RS - Network Data Representation for Rust
//!
//! Une implémentation en Rust de NDR (Network Data Representation) conforme à la
//! spécification DCE 1.1 et MS-RPCE.
//!
//! ## Installation
//!
//! ```toml
//! [dependencies]
//! ndr-rs = "0.1"
//! ```
//!
//! ## Usage rapide
//!
//! ```rust
//! use ndr_rs::{Ndr, NdrSerialize, NdrDeserialize};
//!
//! #[derive(Debug, PartialEq, NdrSerialize, NdrDeserialize)]
//! struct Person {
//!     id: u32,
//!     name: String,
//!     age: u8,
//! }
//!
//! let ndr = Ndr::new();
//! let alice = Person { id: 1, name: "Alice".to_string(), age: 30 };
//!
//! let bytes = ndr.serialize(&alice).unwrap();
//! let decoded: Person = ndr.deserialize(&bytes).unwrap();
//!
//! assert_eq!(alice, decoded);
//! ```

// Macros derive (si feature activée)
#[cfg(feature = "derive")]
pub use ndr_derive::{NdrDeserialize, NdrSerialize};

// Modules
pub mod api;
pub mod constructed;
pub mod core;
pub mod drep;
pub mod error;
pub mod pipe;
pub mod primitives;

// Ré-exports publics
pub use api::{from_ndr, to_ndr, Ndr};
pub use constructed::{
    FullPtr, NdrConformantArray, NdrConformantVaryingArray, NdrFixedArray, NdrString,
    NdrVaryingArray, NdrWString, RefPtr, UniquePtr,
};
pub use drep::{ByteOrder, CharFormat, DataRepresentation, FloatFormat, TransferSyntax};
pub use error::{NdrError, NdrResult};

// Core traits (nécessaires pour derive)
pub use core::{NdrCursor, NdrDeserialize, NdrSerialize};
