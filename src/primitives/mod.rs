//! NDR Primitive Types
//!
//! This module implements serialization/deserialization for all NDR primitive types:
//! - Boolean
//! - Integer (8, 16, 32, 64 bits, signed and unsigned)
//! - Character (ASCII/EBCDIC)
//! - Float (IEEE, VAX, Cray, IBM)
//! - Octet (uninterpreted bytes)

pub mod boolean;
pub mod char;
pub mod float;
pub mod integer;
pub mod octet;
// Re-export the implementations so they're available
