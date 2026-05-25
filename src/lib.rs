//! # msrpce-ndr
//!
//! `msrpce-ndr` serializes and deserializes Microsoft RPC Network Data
//! Representation payloads. It covers the NDR data layer used by MS-RPCE:
//! primitive values, DREP, arrays, strings, unions, pointer referents, and
//! NDR32/NDR64 transfer syntax selection.
//!
//! The crate does not implement the complete RPC transport or PDU state
//! machine. Use it when you already have an MS-RPCE stub payload to encode or
//! decode.
//!
//! ## Installation
//!
//! ```toml
//! [dependencies]
//! msrpce-ndr = { version = "0.1", features = ["derive"] }
//! ```
//!
//! ## Quick start
//!
//! Use [`to_ndr`] and [`from_ndr`] for the default Windows-compatible NDR32
//! context:
//!
//! ```rust
//! use msrpce_ndr::{from_ndr, to_ndr, NdrSerialize, NdrDeserialize};
//!
//! #[derive(Debug, PartialEq, NdrSerialize, NdrDeserialize)]
//! struct Person {
//!     id: u32,
//!     name: String,
//!     age: u8,
//! }
//!
//! let alice = Person { id: 1, name: "Alice".to_string(), age: 30 };
//!
//! let bytes = to_ndr(&alice).unwrap();
//! let decoded: Person = from_ndr(&bytes).unwrap();
//!
//! assert_eq!(alice, decoded);
//! ```
//!
//! Use [`Ndr`] directly when you need a reusable or customized context:
//!
//! ```rust
//! use msrpce_ndr::{Ndr, NdrSerialize, NdrDeserialize};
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
//!
//! ## Transfer syntax
//!
//! [`Ndr::new`] creates a Windows-compatible NDR32 context. Use
//! [`Ndr::new_ndr64`] for NDR64, or [`Ndr::with_drep_and_syntax`] when the data
//! representation and transfer syntax are negotiated elsewhere.
//!
//! ## Derive macros
//!
//! With the default `derive` feature enabled, structs and enums can derive
//! [`NdrSerialize`] and [`NdrDeserialize`]. Enum derives require
//! `#[ndr(tag_type = ...)]` on the enum and `#[ndr(tag = ...)]` on every
//! variant so the generated wire discriminant is explicit.

// Macros derive (si feature activée)
#[cfg(feature = "derive")]
pub use msrpce_ndr_derive::{NdrDeserialize, NdrSerialize};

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
    DeserializePtrContext, EmbeddedPtr, FullPtr, FullPtrContext, NdrConformantArray,
    NdrConformantVaryingArray, NdrFixedArray, NdrString, NdrVaryingArray, NdrWString, RefPtr,
    SerializePtrContext, UniquePtr,
};
pub use drep::{ByteOrder, CharFormat, DataRepresentation, FloatFormat, TransferSyntax};
pub use error::{NdrError, NdrResult};

// Core traits (nécessaires pour derive)
pub use core::{NdrCursor, NdrDeserialize, NdrSerialize};
