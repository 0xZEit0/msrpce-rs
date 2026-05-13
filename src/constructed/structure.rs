//! NDR Structure Types
//!
//! According to the NDR specification, structures are ordered collections of members.
//!
//! Special rules:
//! - A conformant array can appear only as the last member of a structure
//! - A structure containing a conformant array can only appear as the last member
//!   of another structure (conformance propagation)
//! - Structure alignment is the largest alignment of its fields
//!
//! # Example
//! ```
//! use ndr_rs::{NdrSerialize, NdrDeserialize, NdrCursor, DataRepresentation};
//!
//! struct MyStruct {
//!     a: u32,
//!     b: u16,
//!     c: u8,
//! }
//!
//! impl NdrSerialize for MyStruct {
//!     fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
//!         self.a.serialize(cursor)?;
//!         self.b.serialize(cursor)?;
//!         self.c.serialize(cursor)?;
//!         Ok(())
//!     }
//! }
//!
//! impl NdrDeserialize for MyStruct {
//!     fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
//!         Ok(MyStruct {
//!             a: u32::deserialize(cursor)?,
//!             b: u16::deserialize(cursor)?,
//!             c: u8::deserialize(cursor)?,
//!         })
//!     }
//! }
//! ```

use crate::core::NdrCursor;

/// Helper trait for structures that contain a conformant array as their last member.
///
/// When a structure has a conformant array as its last member, the conformance
/// information (max count) is moved to the beginning of the structure.
pub trait ConformantStructure {
    /// The type of the conformant array (usually Vec<T>)
    type ArrayType;

    /// Serializes the structure with its conformance information at the beginning
    fn serialize_conformant(&self, cursor: &mut NdrCursor) -> Result<(), String>;

    /// Deserializes the structure with conformance information at the beginning
    fn deserialize_conformant(cursor: &mut NdrCursor) -> Result<Self, String>
    where
        Self: Sized;
}

/// Helper for structures with a varying array as the last member.
pub trait VaryingStructure {
    type ArrayType;

    fn serialize_varying(&self, cursor: &mut NdrCursor) -> Result<(), String>;
    fn deserialize_varying(cursor: &mut NdrCursor) -> Result<Self, String>
    where
        Self: Sized;
}

/// Helper for structures with a conformant-varying array as the last member.
pub trait ConformantVaryingStructure {
    type ArrayType;

    fn serialize_conformant_varying(&self, cursor: &mut NdrCursor) -> Result<(), String>;
    fn deserialize_conformant_varying(cursor: &mut NdrCursor) -> Result<Self, String>
    where
        Self: Sized;
}

// ========== Structure Field Alignment Calculator ==========

/// Calculates the offset of each field in a structure based on NDR alignment rules.
///
/// This is useful for debugging and validation.
pub fn calculate_field_offsets<F>(fields: &[(F, usize)]) -> Vec<usize>
where
    F: std::fmt::Debug,
{
    let mut offsets = Vec::new();
    let mut current_offset = 0;

    for (_, alignment) in fields {
        // Align current offset to field's alignment
        let padding = (alignment - (current_offset % alignment)) % alignment;
        current_offset += padding;
        offsets.push(current_offset);
        current_offset += 1; // Placeholder size, actual size depends on type
    }

    offsets
}

/// Returns the alignment required for a composite type (largest alignment of its fields).
pub fn composite_alignment(field_alignments: &[usize]) -> usize {
    field_alignments.iter().copied().max().unwrap_or(1)
}

// ========== Auto-implementation helper ==========

/// Macro to simplify NDR implementation for simple structures.
///
/// # Example
/// ```ignore
/// use ndr_rs::impl_ndr_for_struct;
///
/// struct MyStruct {
///     a: u32,
///     b: u16,
///     c: u8,
/// }
///
/// impl_ndr_for_struct!(MyStruct, a: u32, b: u16, c: u8);
/// ```
#[macro_export]
macro_rules! impl_ndr_for_struct {
    ($struct_name:ident, $($field_name:ident: $field_type:ty),* $(,)?) => {
        impl $crate::core::NdrSerialize for $struct_name {
            fn serialize(&self, cursor: &mut $crate::core::NdrCursor) -> Result<(), String> {
                $(
                    self.$field_name.serialize(cursor)?;
                )*
                Ok(())
            }
        }

        impl $crate::core::NdrDeserialize for $struct_name {
            fn deserialize(cursor: &mut $crate::core::NdrCursor) -> Result<Self, String> {
                Ok($struct_name {
                    $(
                        $field_name: <$field_type>::deserialize(cursor)?,
                    )*
                })
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{NdrCursor, NdrDeserialize, NdrSerialize};
    use crate::drep::DataRepresentation;

    fn create_cursor(buffer: &mut [u8]) -> NdrCursor<'_> {
        NdrCursor::new(buffer, DataRepresentation::windows_default())
    }

    // ========== Simple Structure Tests ==========

    #[derive(Debug, PartialEq)]
    struct SimpleStruct {
        a: u32,
        b: u16,
        c: u8,
    }

    impl NdrSerialize for SimpleStruct {
        fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
            self.a.serialize(cursor)?;
            self.b.serialize(cursor)?;
            self.c.serialize(cursor)?;
            Ok(())
        }
    }

    impl NdrDeserialize for SimpleStruct {
        fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
            Ok(SimpleStruct {
                a: u32::deserialize(cursor)?,
                b: u16::deserialize(cursor)?,
                c: u8::deserialize(cursor)?,
            })
        }
    }

    #[test]
    fn test_simple_structure() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_cursor(&mut buffer);

        let original = SimpleStruct {
            a: 0x12345678,
            b: 0xABCD,
            c: 0x42,
        };

        original.serialize(&mut cursor).unwrap();

        // Verify layout: u32 (4) + u16 (aligned to 2) + u8 (aligned to 1)
        // Position after u32: 4
        // u16 writes at 4, advances to 6
        // u8 writes at 6, advances to 7
        assert_eq!(cursor.position(), 7);

        cursor.reset_position();
        let deserialized = SimpleStruct::deserialize(&mut cursor).unwrap();

        assert_eq!(original, deserialized);
    }

    // ========== Structure with Mixed Sizes ==========

    #[derive(Debug, PartialEq)]
    struct MixedStruct {
        a: u8,
        b: u32,
        c: u16,
        d: u8,
    }

    impl NdrSerialize for MixedStruct {
        fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
            self.a.serialize(cursor)?; // position 0->1
            self.b.serialize(cursor)?; // align to 4, padding 3 bytes, position 1->4->8
            self.c.serialize(cursor)?; // align to 2? position 8 is even, write at 8->10
            self.d.serialize(cursor)?; // position 10->11
            Ok(())
        }
    }

    impl NdrDeserialize for MixedStruct {
        fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
            Ok(MixedStruct {
                a: u8::deserialize(cursor)?,
                b: u32::deserialize(cursor)?,
                c: u16::deserialize(cursor)?,
                d: u8::deserialize(cursor)?,
            })
        }
    }

    #[test]
    fn test_mixed_structure_alignment() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_cursor(&mut buffer);

        let original = MixedStruct {
            a: 0xAA,
            b: 0xBBCCDDEE,
            c: 0xFF00,
            d: 0x42,
        };

        original.serialize(&mut cursor).unwrap();

        // Check that the padding bytes are present (position 1,2,3 are padding)
        assert_eq!(cursor.position(), 11); // 1 + padding(3) + 4 + 2 + 1 = 11

        cursor.reset_position();
        let deserialized = MixedStruct::deserialize(&mut cursor).unwrap();

        assert_eq!(original, deserialized);
    }

    // ========== Nested Structures ==========

    #[derive(Debug, PartialEq)]
    struct InnerStruct {
        x: u16,
        y: u16,
    }

    impl NdrSerialize for InnerStruct {
        fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
            self.x.serialize(cursor)?;
            self.y.serialize(cursor)?;
            Ok(())
        }
    }

    impl NdrDeserialize for InnerStruct {
        fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
            Ok(InnerStruct {
                x: u16::deserialize(cursor)?,
                y: u16::deserialize(cursor)?,
            })
        }
    }

    #[derive(Debug, PartialEq)]
    struct OuterStruct {
        a: u32,
        inner: InnerStruct,
        b: u8,
    }

    impl NdrSerialize for OuterStruct {
        fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
            self.a.serialize(cursor)?;
            self.inner.serialize(cursor)?;
            self.b.serialize(cursor)?;
            Ok(())
        }
    }

    impl NdrDeserialize for OuterStruct {
        fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
            Ok(OuterStruct {
                a: u32::deserialize(cursor)?,
                inner: InnerStruct::deserialize(cursor)?,
                b: u8::deserialize(cursor)?,
            })
        }
    }

    #[test]
    fn test_nested_structures() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_cursor(&mut buffer);

        let original = OuterStruct {
            a: 0x12345678,
            inner: InnerStruct {
                x: 0xABCD,
                y: 0xEF00,
            },
            b: 0x42,
        };

        original.serialize(&mut cursor).unwrap();

        cursor.reset_position();
        let deserialized = OuterStruct::deserialize(&mut cursor).unwrap();

        assert_eq!(original, deserialized);
    }

    // ========== Structure Alignment Calculation Test ==========

    #[test]
    fn test_alignment_calculation() {
        // Test that the largest alignment in a structure determines its alignment
        let alignments = vec![1, 4, 2];
        let composite_align = composite_alignment(&alignments);
        assert_eq!(composite_align, 4);

        let alignments2 = vec![2, 2, 2];
        let composite_align2 = composite_alignment(&alignments2);
        assert_eq!(composite_align2, 2);

        let alignments3 = vec![8, 4, 1];
        let composite_align3 = composite_alignment(&alignments3);
        assert_eq!(composite_align3, 8);
    }

    // ========== Struct with Array Field ==========

    #[derive(Debug, PartialEq)]
    struct StructWithArray {
        len: u32,
        data: [u8; 4], // Fixed array
    }

    impl NdrSerialize for StructWithArray {
        fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
            self.len.serialize(cursor)?;
            // Fixed array serializes its elements directly
            for byte in &self.data {
                byte.serialize(cursor)?;
            }
            Ok(())
        }
    }

    impl NdrDeserialize for StructWithArray {
        fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
            Ok(StructWithArray {
                len: u32::deserialize(cursor)?,
                data: [
                    u8::deserialize(cursor)?,
                    u8::deserialize(cursor)?,
                    u8::deserialize(cursor)?,
                    u8::deserialize(cursor)?,
                ],
            })
        }
    }

    #[test]
    fn test_struct_with_fixed_array() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_cursor(&mut buffer);

        let original = StructWithArray {
            len: 4,
            data: [0xAA, 0xBB, 0xCC, 0xDD],
        };

        original.serialize(&mut cursor).unwrap();

        cursor.reset_position();
        let deserialized = StructWithArray::deserialize(&mut cursor).unwrap();

        assert_eq!(original, deserialized);
    }

    // ========== Zero-sized struct ==========

    #[derive(Debug, PartialEq)]
    struct EmptyStruct;

    impl NdrSerialize for EmptyStruct {
        fn serialize(&self, _cursor: &mut NdrCursor) -> Result<(), String> {
            Ok(()) // Nothing to serialize
        }
    }

    impl NdrDeserialize for EmptyStruct {
        fn deserialize(_cursor: &mut NdrCursor) -> Result<Self, String> {
            Ok(EmptyStruct)
        }
    }

    #[test]
    fn test_empty_struct() {
        let mut buffer = [0u8; 0];
        let mut cursor = create_cursor(&mut buffer);

        let original = EmptyStruct;
        original.serialize(&mut cursor).unwrap();

        assert_eq!(cursor.position(), 0);

        let deserialized = EmptyStruct::deserialize(&mut cursor).unwrap();
        assert_eq!(original, deserialized);
    }

    // ========== Macro test ==========

    // Test using the macro
    #[allow(dead_code)]
    #[derive(Debug, PartialEq)]
    struct MacroStruct {
        x: u32,
        y: u16,
        z: u8,
    }

    // Uncomment to test the macro
    // impl_ndr_for_struct!(MacroStruct, x: u32, y: u16, z: u8);

    // ========== Structure with Optional Fields (using Option) ==========

    #[derive(Debug, PartialEq)]
    struct StructWithOption {
        required: u32,
        optional: Option<u16>,
    }

    impl NdrSerialize for StructWithOption {
        fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
            self.required.serialize(cursor)?;

            // For Option, we need a discriminator to know if it's present
            // In NDR, this is typically handled by a separate flag or using pointers
            // Simple approach: serialize a boolean flag followed by value if present
            match self.optional {
                Some(val) => {
                    true.serialize(cursor)?;
                    val.serialize(cursor)?;
                }
                None => {
                    false.serialize(cursor)?;
                }
            }
            Ok(())
        }
    }

    impl NdrDeserialize for StructWithOption {
        fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
            let required = u32::deserialize(cursor)?;
            let has_optional = bool::deserialize(cursor)?;

            let optional = if has_optional {
                Some(u16::deserialize(cursor)?)
            } else {
                None
            };

            Ok(StructWithOption { required, optional })
        }
    }

    #[test]
    fn test_struct_with_option() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_cursor(&mut buffer);

        let original = StructWithOption {
            required: 42,
            optional: Some(1234),
        };

        original.serialize(&mut cursor).unwrap();

        cursor.reset_position();
        let deserialized = StructWithOption::deserialize(&mut cursor).unwrap();

        assert_eq!(original, deserialized);
    }

    #[test]
    fn test_struct_with_option_none() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_cursor(&mut buffer);

        let original = StructWithOption {
            required: 42,
            optional: None,
        };

        original.serialize(&mut cursor).unwrap();

        cursor.reset_position();
        let deserialized = StructWithOption::deserialize(&mut cursor).unwrap();

        assert_eq!(original, deserialized);
    }
}
