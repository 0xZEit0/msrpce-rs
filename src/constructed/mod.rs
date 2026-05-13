//! NDR Constructed Types
//!
//! This module implements serialization/deserialization for NDR constructed types:
//! - Arrays (fixed, conformant, varying)
//! - Strings
//! - Structures

mod array;
mod pointer;
mod string;
mod structure;
mod union;

pub use array::*;
pub use pointer::*;
pub use string::*;
pub use structure::*;
pub use union::*;
