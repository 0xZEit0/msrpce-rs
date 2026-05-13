//! NDR Uninterpreted Octet types serialization/deserialization
//!
//! According to the NDR specification, uninterpreted octets are bytes for which
//! no internal format is defined and on which no format conversions are made.
//!
//! # Important
//! Unlike other primitive types, octets are NEVER converted. They are transmitted
//! exactly as-is, regardless of the DREP format label.
//!
//! # Note on u8
//! The `u8` type is already implemented as an integer in `integer.rs`.
//! For single octets, use `u8` directly. This module provides implementations
//! for arrays and vectors of octets.

use crate::core::{NdrCursor, NdrDeserialize, NdrSerialize};

// ========== Fixed-size Octet Arrays ==========

/// Serializes a fixed-size array of uninterpreted octets.
///
/// # NDR Format
/// - Elements are transmitted in order
/// - No conversion applied to individual bytes
/// - No alignment between elements
impl<const N: usize> NdrSerialize for [u8; N] {
    fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
        cursor.write_bytes(self)
    }
}

impl<const N: usize> NdrDeserialize for [u8; N] {
    fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
        let bytes = cursor.read_bytes(N)?;
        let mut array = [0u8; N];
        array.copy_from_slice(bytes);
        Ok(array)
    }
}

// ========== Dynamic Octet Vectors ==========

/// Serializes a dynamic vector of uninterpreted octets.
///
/// # NDR Format
/// - First: length (u32) indicating number of octets
/// - Then: the octets themselves
/// - The length is subject to integer serialization rules (endianness!)
/// - The octets themselves are NOT converted
impl NdrSerialize for Vec<u8> {
    fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
        cursor.write_count(self.len() as u64)?;
        // Serialize the raw bytes with NO conversion
        cursor.write_bytes(self)
    }
}

impl NdrDeserialize for Vec<u8> {
    fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
        let len = usize::try_from(cursor.read_count()?)
            .map_err(|_| "Octet vector length exceeds usize::MAX".to_string())?;
        // Read exactly that many bytes
        let bytes = cursor.read_bytes(len)?;
        Ok(bytes.to_vec())
    }
}

// ========== Byte Slice (reference) ==========

/// Serializes a byte slice as uninterpreted octets.
///
/// # Note
/// This only works for serialization, not deserialization,
/// because deserialization would need to allocate.
impl<'a> NdrSerialize for &'a [u8] {
    fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
        cursor.write_count(self.len() as u64)?;
        cursor.write_bytes(self)
    }
}

// ========== Bytes wrapper for explicit octet semantics ==========

/// A wrapper type that explicitly indicates uninterpreted octet data.
///
/// This is useful for distinguishing between:
/// - `u8` as an integer (subject to endianness if larger, but u8 has none)
/// - `Octet` as raw byte data (semantic difference)
///
/// In NDR, the distinction is important because octets are never converted,
/// while characters might be converted between ASCII/EBCDIC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Octet(pub u8);

impl Octet {
    pub fn new(value: u8) -> Self {
        Self(value)
    }

    pub fn value(&self) -> u8 {
        self.0
    }
}

impl NdrSerialize for Octet {
    fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
        cursor.write_u8(self.0)
    }
}

impl NdrDeserialize for Octet {
    fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
        Ok(Octet(cursor.read_u8()?))
    }
}

/// A wrapper type for a dynamic vector of octets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OctetVector(pub Vec<u8>);

impl OctetVector {
    pub fn new(data: Vec<u8>) -> Self {
        Self(data)
    }

    pub fn into_inner(self) -> Vec<u8> {
        self.0
    }

    pub fn as_slice(&self) -> &[u8] {
        &self.0
    }
}

impl NdrSerialize for OctetVector {
    fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
        cursor.write_count(self.0.len() as u64)?;
        cursor.write_bytes(&self.0)
    }
}

impl NdrDeserialize for OctetVector {
    fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
        let len = usize::try_from(cursor.read_count()?)
            .map_err(|_| "Octet vector length exceeds usize::MAX".to_string())?;
        let bytes = cursor.read_bytes(len)?;
        Ok(OctetVector(bytes.to_vec()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::NdrCursor;
    use crate::drep::DataRepresentation;

    fn create_test_cursor(buffer: &mut [u8]) -> NdrCursor<'_> {
        let drep = DataRepresentation::windows_default();
        NdrCursor::new(buffer, drep)
    }

    #[test]
    fn test_round_trip_fixed_array() {
        let mut buffer = [0u8; 5];
        let mut cursor = create_test_cursor(&mut buffer);

        let original = [0xAA, 0xBB, 0xCC, 0xDD, 0xEE];
        original.serialize(&mut cursor).unwrap();
        cursor.reset_position();
        let deserialized = <[u8; 5]>::deserialize(&mut cursor).unwrap();

        assert_eq!(original, deserialized);
    }

    #[test]
    fn test_round_trip_fixed_array_zeroes() {
        let mut buffer = [0u8; 4];
        let mut cursor = create_test_cursor(&mut buffer);

        let original = [0x01, 0x02, 0x03, 0x04];
        original.serialize(&mut cursor).unwrap();

        // Vérification via round-trip plutôt qu'accès direct
        cursor.reset_position();
        let deserialized = <[u8; 4]>::deserialize(&mut cursor).unwrap();
        assert_eq!(original, deserialized);
        assert_eq!(cursor.position(), 4);
    }

    #[test]
    fn test_round_trip_vec() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_test_cursor(&mut buffer);

        let original = vec![0xDE, 0xAD, 0xBE, 0xEF, 0xCA, 0xFE];
        original.serialize(&mut cursor).unwrap();
        cursor.reset_position();
        let deserialized = Vec::<u8>::deserialize(&mut cursor).unwrap();

        assert_eq!(original, deserialized);
    }

    #[test]
    fn test_round_trip_vec_with_verification() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_test_cursor(&mut buffer);

        let original = vec![0x01, 0x02, 0x03, 0x04];
        original.serialize(&mut cursor).unwrap();

        // Pour vérifier le contenu, on crée un nouveau cursor en lecture seule
        let mut read_cursor = create_test_cursor(&mut buffer);
        let deserialized = Vec::<u8>::deserialize(&mut read_cursor).unwrap();

        assert_eq!(original, deserialized);
        assert_eq!(read_cursor.position(), 4 + 4); // length (4) + data (4)
    }

    #[test]
    fn test_round_trip_empty_vec() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_test_cursor(&mut buffer);

        let original: Vec<u8> = vec![];
        original.serialize(&mut cursor).unwrap();
        cursor.reset_position();
        let deserialized = Vec::<u8>::deserialize(&mut cursor).unwrap();

        assert!(deserialized.is_empty());
    }

    #[test]
    fn test_empty_vec_length_zero() {
        let mut buffer = [0u8; 4];
        let mut cursor = create_test_cursor(&mut buffer);

        let original: Vec<u8> = vec![];
        original.serialize(&mut cursor).unwrap();

        // Vérifier que la longueur est 0 en lisant le u32
        cursor.reset_position();
        let len = u32::deserialize(&mut cursor).unwrap();
        assert_eq!(len, 0);
    }

    #[test]
    fn test_octet_wrapper() {
        let mut buffer = [0u8; 1];
        let mut cursor = create_test_cursor(&mut buffer);

        let original = Octet(0x42);
        original.serialize(&mut cursor).unwrap();

        cursor.reset_position();
        let deserialized = Octet::deserialize(&mut cursor).unwrap();

        assert_eq!(original.0, deserialized.0);
        assert_eq!(original.value(), 0x42);
    }

    #[test]
    fn test_octet_vector() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_test_cursor(&mut buffer);

        let original = OctetVector(vec![0x01, 0x02, 0x03]);
        original.serialize(&mut cursor).unwrap();
        cursor.reset_position();
        let deserialized = OctetVector::deserialize(&mut cursor).unwrap();

        assert_eq!(original.0, deserialized.0);
        assert_eq!(original.as_slice(), deserialized.as_slice());
    }

    #[test]
    fn test_byte_slice_serialization() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_test_cursor(&mut buffer);

        let data = [0xAA, 0xBB, 0xCC];
        let slice: &[u8] = &data;
        slice.serialize(&mut cursor).unwrap();

        cursor.reset_position();
        let deserialized = Vec::<u8>::deserialize(&mut cursor).unwrap();

        assert_eq!(deserialized, vec![0xAA, 0xBB, 0xCC]);
    }

    #[test]
    fn test_vec_with_large_data() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_test_cursor(&mut buffer);

        let original: Vec<u8> = (0..100).map(|i| i as u8).collect();
        original.serialize(&mut cursor).unwrap();

        assert_eq!(cursor.position(), 4 + 100); // length + data

        cursor.reset_position();
        let deserialized = Vec::<u8>::deserialize(&mut cursor).unwrap();

        assert_eq!(original, deserialized);
    }

    #[test]
    fn test_serialize_large_fixed_array() {
        let mut buffer = [0u8; 256];
        let mut cursor = create_test_cursor(&mut buffer);

        let mut original = [0u8; 256];
        for i in 0..256 {
            original[i] = i as u8;
        }
        original.serialize(&mut cursor).unwrap();

        cursor.reset_position();
        let deserialized = <[u8; 256]>::deserialize(&mut cursor).unwrap();

        assert_eq!(original, deserialized);
    }

    #[test]
    fn test_no_conversion_applied() {
        // Ce test vérifie que les octets ne sont PAS convertis par l'endianness
        let data: Vec<u8> = vec![0x01, 0x02, 0x03, 0x04];

        // Sérialisation en little-endian
        let mut buf_le = [0u8; 8];
        let drep_le = DataRepresentation::windows_default();
        let mut cursor_le = NdrCursor::new(&mut buf_le, drep_le);
        data.serialize(&mut cursor_le).unwrap();

        // Sérialisation en big-endian
        let mut buf_be = [0u8; 8];
        let drep_be = DataRepresentation {
            byte_order: crate::drep::ByteOrder::Big,
            char_format: crate::drep::CharFormat::Ascii,
            float_format: crate::drep::FloatFormat::Ieee,
        };
        let mut cursor_be = NdrCursor::new(&mut buf_be, drep_be);
        data.serialize(&mut cursor_be).unwrap();

        // La longueur doit être différente (endianness affecte u32)
        assert_ne!(&buf_le[0..4], &buf_be[0..4]);

        // Mais les données octets doivent être identiques
        assert_eq!(&buf_le[4..8], &buf_be[4..8]);
        assert_eq!(&buf_le[4..8], &[0x01, 0x02, 0x03, 0x04]);

        // Vérification round-trip pour les deux
        let mut cursor_le_read = NdrCursor::new(&mut buf_le, drep_le);
        let deserialized_le = Vec::<u8>::deserialize(&mut cursor_le_read).unwrap();

        let mut cursor_be_read = NdrCursor::new(&mut buf_be, drep_be);
        let deserialized_be = Vec::<u8>::deserialize(&mut cursor_be_read).unwrap();

        assert_eq!(deserialized_le, data);
        assert_eq!(deserialized_be, data);
    }
}
