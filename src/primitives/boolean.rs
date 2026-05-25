//! NDR Boolean type serialization/deserialization
//!
//! According to the NDR specification:
//! - FALSE is represented as a zero octet (all bits 0)
//! - TRUE is represented as a non-zero octet (one or more bits set to 1)

use crate::core::{NdrCursor, NdrDeserialize, NdrSerialize};
use crate::error::NdrResult;

impl NdrSerialize for bool {
    /// Serializes a boolean value into the NDR byte stream.
    ///
    /// # NDR Format
    /// - `false` → `0x00` (zero octet)
    /// - `true`  → `0x01` (non-zero octet, typically 1)
    ///
    /// # Alignment
    /// Booleans have no alignment requirement (size = 1 octet, alignment = 1).
    ///
    /// # Returns
    /// `Ok(())` on success, `Err` if writing fails.
    fn serialize(&self, cursor: &mut NdrCursor) -> NdrResult<()> {
        let byte = if *self { 0x01u8 } else { 0x00u8 };
        cursor.write_u8(byte)
    }
}

impl NdrDeserialize for bool {
    /// Deserializes a boolean value from the NDR byte stream.
    ///
    /// # NDR Format
    /// - Any non-zero octet → `true`
    /// - Zero octet → `false`
    ///
    /// # Alignment
    /// Booleans have no alignment requirement (size = 1 octet, alignment = 1).
    ///
    /// # Returns
    /// `Ok(true)` if the octet is non-zero, `Ok(false)` if zero,
    /// `Err` if reading fails.
    fn deserialize(cursor: &mut NdrCursor) -> NdrResult<Self> {
        let byte = cursor.read_u8()?;
        Ok(byte != 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::NdrCursor;
    use crate::drep::{ByteOrder, CharFormat, DataRepresentation, FloatFormat};

    fn create_test_cursor(buffer: &mut [u8]) -> NdrCursor<'_> {
        let drep = DataRepresentation {
            byte_order: ByteOrder::Little,
            char_format: CharFormat::Ascii,
            float_format: FloatFormat::Ieee,
        };
        NdrCursor::new(buffer, drep)
    }

    #[test]
    fn test_serialize_false() {
        let mut buffer = [0xFFu8; 1];
        let mut cursor = create_test_cursor(&mut buffer);

        false.serialize(&mut cursor).unwrap();

        // On vérifie via le cursor? Non, on ne peut plus accéder à buffer.
        // Solution : on crée un nouveau cursor pour lire
        let mut read_cursor = create_test_cursor(&mut buffer);
        let value = u8::deserialize(&mut read_cursor).unwrap();
        assert_eq!(value, 0x00);
    }

    #[test]
    fn test_serialize_true() {
        let mut buffer = [0x00u8; 1];
        let mut cursor = create_test_cursor(&mut buffer);

        true.serialize(&mut cursor).unwrap();

        let mut read_cursor = create_test_cursor(&mut buffer);
        let value = u8::deserialize(&mut read_cursor).unwrap();
        assert_eq!(value, 0x01);
    }

    #[test]
    fn test_deserialize_false() {
        let mut buffer = [0x00u8; 1];
        let mut cursor = create_test_cursor(&mut buffer);

        let value = bool::deserialize(&mut cursor).unwrap();

        assert!(!value);
        assert_eq!(cursor.position(), 1);
    }

    #[test]
    fn test_deserialize_true_non_zero() {
        let mut buffer = [0x01u8; 1];
        let mut cursor = create_test_cursor(&mut buffer);

        let value = bool::deserialize(&mut cursor).unwrap();

        assert!(value);
        assert_eq!(cursor.position(), 1);
    }

    #[test]
    fn test_round_trip() {
        let test_cases = [true, false];

        for &original in &test_cases {
            let mut buffer = [0u8; 1];
            let mut cursor = create_test_cursor(&mut buffer);

            original.serialize(&mut cursor).unwrap();
            cursor.reset_position();
            let deserialized = bool::deserialize(&mut cursor).unwrap();

            assert_eq!(original, deserialized);
        }
    }
}
