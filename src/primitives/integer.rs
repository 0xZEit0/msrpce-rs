//! NDR Integer types serialization/deserialization
//!
//! According to the NDR specification, integers come in four sizes:
//! - small: 8-bit integer (1 octet)
//! - short: 16-bit integer (2 octets)
//! - long: 32-bit integer (4 octets)
//! - hyper: 64-bit integer (8 octets)
//!
//! Both signed and unsigned variants are supported.
//! Endianness is determined by the DREP format label.

use crate::core::{NdrCursor, NdrDeserialize, NdrSerialize};

// ========== Unsigned Integers ==========

impl NdrSerialize for u8 {
    /// Serializes an 8-bit unsigned integer.
    ///
    /// # NDR Format
    /// - Size: 1 octet
    /// - Alignment: 1 (no alignment required)
    /// - Endianness: Not applicable (single octet)
    fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
        cursor.write_u8(*self)
    }
}

impl NdrDeserialize for u8 {
    fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
        cursor.read_u8()
    }
}

impl NdrSerialize for u16 {
    /// Serializes a 16-bit unsigned integer.
    ///
    /// # NDR Format
    /// - Size: 2 octets
    /// - Alignment: 2
    /// - Endianness: Respects DREP byte_order
    fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
        cursor.align(2)?;
        cursor.write_u16(*self)
    }
}

impl NdrDeserialize for u16 {
    fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
        cursor.align(2)?;
        cursor.read_u16()
    }
}

impl NdrSerialize for u32 {
    /// Serializes a 32-bit unsigned integer.
    ///
    /// # NDR Format
    /// - Size: 4 octets
    /// - Alignment: 4
    /// - Endianness: Respects DREP byte_order
    fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
        cursor.align(4)?;
        cursor.write_u32(*self)
    }
}

impl NdrDeserialize for u32 {
    fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
        cursor.align(4)?;
        cursor.read_u32()
    }
}

impl NdrSerialize for u64 {
    /// Serializes a 64-bit unsigned integer.
    ///
    /// # NDR Format
    /// - Size: 8 octets
    /// - Alignment: 8
    /// - Endianness: Respects DREP byte_order
    fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
        cursor.align(8)?;
        cursor.write_u64(*self)
    }
}

impl NdrDeserialize for u64 {
    fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
        cursor.align(8)?;
        cursor.read_u64()
    }
}

// ========== Signed Integers ==========

impl NdrSerialize for i8 {
    /// Serializes an 8-bit signed integer.
    ///
    /// # NDR Format
    /// - Represented in two's complement
    /// - Size: 1 octet
    /// - Alignment: 1
    fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
        cursor.write_u8(*self as u8)
    }
}

impl NdrDeserialize for i8 {
    fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
        let byte = cursor.read_u8()?;
        Ok(byte as i8)
    }
}

impl NdrSerialize for i16 {
    /// Serializes a 16-bit signed integer.
    ///
    /// # NDR Format
    /// - Represented in two's complement
    /// - Size: 2 octets
    /// - Alignment: 2
    /// - Endianness: Respects DREP byte_order
    fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
        cursor.align(2)?;
        cursor.write_i16(*self)
    }
}

impl NdrDeserialize for i16 {
    fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
        cursor.align(2)?;
        cursor.read_i16()
    }
}

impl NdrSerialize for i32 {
    /// Serializes a 32-bit signed integer.
    ///
    /// # NDR Format
    /// - Represented in two's complement
    /// - Size: 4 octets
    /// - Alignment: 4
    /// - Endianness: Respects DREP byte_order
    fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
        cursor.align(4)?;
        cursor.write_i32(*self)
    }
}

impl NdrDeserialize for i32 {
    fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
        cursor.align(4)?;
        cursor.read_i32()
    }
}

impl NdrSerialize for i64 {
    /// Serializes a 64-bit signed integer.
    ///
    /// # NDR Format
    /// - Represented in two's complement
    /// - Size: 8 octets
    /// - Alignment: 8
    /// - Endianness: Respects DREP byte_order
    fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
        cursor.align(8)?;
        cursor.write_i64(*self)
    }
}

impl NdrDeserialize for i64 {
    fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
        cursor.align(8)?;
        cursor.read_i64()
    }
}

// ========== Extended Integer Types (usize/isize) ==========

/// Note: usize and isize are platform-dependent (32 or 64 bits).
/// For portable NDR serialization, it's recommended to use explicit
/// u32/u64 or i32/i64 instead.
///
/// These implementations use 32 bits on 32-bit platforms and 64 bits on 64-bit platforms.
/// They may cause portability issues across different architectures.
#[cfg(target_pointer_width = "32")]
impl NdrSerialize for usize {
    fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
        (*self as u32).serialize(cursor)
    }
}

#[cfg(target_pointer_width = "32")]
impl NdrDeserialize for usize {
    fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
        let value = u32::deserialize(cursor)?;
        Ok(value as usize)
    }
}

#[cfg(target_pointer_width = "64")]
impl NdrSerialize for usize {
    fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
        (*self as u64).serialize(cursor)
    }
}

#[cfg(target_pointer_width = "64")]
impl NdrDeserialize for usize {
    fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
        let value = u64::deserialize(cursor)?;
        Ok(value as usize)
    }
}

#[cfg(target_pointer_width = "32")]
impl NdrSerialize for isize {
    fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
        (*self as i32).serialize(cursor)
    }
}

#[cfg(target_pointer_width = "32")]
impl NdrDeserialize for isize {
    fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
        let value = i32::deserialize(cursor)?;
        Ok(value as isize)
    }
}

#[cfg(target_pointer_width = "64")]
impl NdrSerialize for isize {
    fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
        (*self as i64).serialize(cursor)
    }
}

#[cfg(target_pointer_width = "64")]
impl NdrDeserialize for isize {
    fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
        let value = i64::deserialize(cursor)?;
        Ok(value as isize)
    }
}

// ========== Enumerated Types ==========

/// NDR represents enumerated types as signed 16-bit integers (short).
///
/// This is a helper trait to mark enums that correspond to NDR enums.
/// The recommended way to implement NDR enums is:
/// ```
/// #[repr(i16)]
/// enum MyEnum {
///     Value1 = 0,
///     Value2 = 1,
///     Value3 = 2,
/// }
///
/// impl NdrSerialize for MyEnum {
///     fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
///         (*self as i16).serialize(cursor)
///     }
/// }
/// ```
///
/// Note: For compatibility with older DCE/RPC versions, enums are 32-bit in some contexts.
/// Check your specification to confirm.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::NdrCursor;
    use crate::drep::{ByteOrder, CharFormat, DataRepresentation, FloatFormat};

    fn create_test_cursor(buffer: &mut [u8], byte_order: ByteOrder) -> NdrCursor<'_> {
        let drep = DataRepresentation {
            byte_order,
            char_format: CharFormat::Ascii,
            float_format: FloatFormat::Ieee,
        };
        NdrCursor::new(buffer, drep)
    }

    // Test simple sans vérifier buffer directement
    #[test]
    fn test_round_trip_u16() {
        let test_values = [0u16, 1, 0x1234, 0xFFFF, 0x7FFF, 0x8000];

        for &original in &test_values {
            for &byte_order in &[ByteOrder::Little, ByteOrder::Big] {
                let mut buffer = [0u8; 2];
                let mut cursor = create_test_cursor(&mut buffer, byte_order);

                original.serialize(&mut cursor).unwrap();
                cursor.reset_position();
                let deserialized = u16::deserialize(&mut cursor).unwrap();

                assert_eq!(original, deserialized);
            }
        }
    }

    #[test]
    fn test_round_trip_u32() {
        let test_values = [0u32, 1, 0x12345678, 0xFFFFFFFF];

        for &original in &test_values {
            for &byte_order in &[ByteOrder::Little, ByteOrder::Big] {
                let mut buffer = [0u8; 4];
                let mut cursor = create_test_cursor(&mut buffer, byte_order);

                original.serialize(&mut cursor).unwrap();
                cursor.reset_position();
                let deserialized = u32::deserialize(&mut cursor).unwrap();

                assert_eq!(original, deserialized);
            }
        }
    }

    #[test]
    fn test_round_trip_i16() {
        let test_values = [0i16, 1, -1, 12345, -12345, 32767, -32768];

        for &original in &test_values {
            let mut buffer = [0u8; 2];
            let mut cursor = create_test_cursor(&mut buffer, ByteOrder::Little);

            original.serialize(&mut cursor).unwrap();
            cursor.reset_position();
            let deserialized = i16::deserialize(&mut cursor).unwrap();

            assert_eq!(original, deserialized);
        }
    }

    #[test]
    fn test_little_vs_big_endian() {
        let value: u32 = 0x12345678;

        let mut buf_le = [0u8; 4];
        let mut cursor_le = create_test_cursor(&mut buf_le, ByteOrder::Little);
        value.serialize(&mut cursor_le).unwrap();

        let mut buf_be = [0u8; 4];
        let mut cursor_be = create_test_cursor(&mut buf_be, ByteOrder::Big);
        value.serialize(&mut cursor_be).unwrap();

        // Les bytes doivent être différents
        assert_ne!(buf_le, buf_be);

        // Les deux doivent se désérialiser correctement
        let mut cursor_le_read = create_test_cursor(&mut buf_le, ByteOrder::Little);
        let val_le = u32::deserialize(&mut cursor_le_read).unwrap();

        let mut cursor_be_read = create_test_cursor(&mut buf_be, ByteOrder::Big);
        let val_be = u32::deserialize(&mut cursor_be_read).unwrap();

        assert_eq!(val_le, val_be);
        assert_eq!(val_le, value);
    }

    #[test]
    fn test_alignment_behavior() {
        let mut buffer = [0u8; 16];
        let mut cursor = create_test_cursor(&mut buffer, ByteOrder::Little);

        let start_pos = cursor.position();
        u8::serialize(&0xAAu8, &mut cursor).unwrap();
        assert_eq!(cursor.position(), start_pos + 1);

        u16::serialize(&0xBBCCu16, &mut cursor).unwrap();
        // Après u8, on devrait avoir 1 byte de padding + 2 bytes = position 4
        assert_eq!(cursor.position(), 4);

        u32::serialize(&0xDDEEFF00u32, &mut cursor).unwrap();
        assert_eq!(cursor.position(), 8);

        u64::serialize(&0x1122334455667788u64, &mut cursor).unwrap();
        assert_eq!(cursor.position(), 16);
    }
}
