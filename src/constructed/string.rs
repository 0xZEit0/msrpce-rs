//! NDR String Types
//!
//! According to the NDR specification, strings are arrays of characters
//! (or octets) with a NULL terminator.
//!
//! Two string types are defined:
//! - Varying String: [offset, actual_count] + characters (includes NULL)
//! - Conformant-Varying String: [max_count, offset, actual_count] + characters
//!
//! # Important
//! The actual_count includes the NULL terminator.
//! Strings must always have at least 1 element (the terminator).

use crate::core::{NdrCursor, NdrDeserialize, NdrSerialize};
use crate::error::NdrResult;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NdrString(pub String);

impl NdrString {
    pub fn new(value: impl Into<String>) -> NdrResult<Self> {
        let value = value.into();
        if !value.is_ascii() {
            return Err("NDR char strings require ASCII data".into());
        }
        Ok(Self(value))
    }

    pub fn into_inner(self) -> String {
        self.0
    }
}

impl NdrSerialize for NdrString {
    fn serialize(&self, cursor: &mut NdrCursor) -> NdrResult<()> {
        serialize_conformant_varying_string(cursor, (self.0.len() + 1) as u64, 0, &self.0)
    }
}

impl NdrDeserialize for NdrString {
    fn deserialize(cursor: &mut NdrCursor) -> NdrResult<Self> {
        Ok(Self(deserialize_conformant_varying_string(cursor)?))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NdrWString(pub String);

impl NdrWString {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn into_inner(self) -> String {
        self.0
    }
}

impl NdrSerialize for NdrWString {
    fn serialize(&self, cursor: &mut NdrCursor) -> NdrResult<()> {
        let units: Vec<u16> = self.0.encode_utf16().collect();
        let count = (units.len() + 1) as u64;
        cursor.write_count(count)?;
        cursor.write_count(0)?;
        cursor.write_count(count)?;
        for unit in units {
            unit.serialize(cursor)?;
        }
        0u16.serialize(cursor)
    }
}

impl NdrDeserialize for NdrWString {
    fn deserialize(cursor: &mut NdrCursor) -> NdrResult<Self> {
        let max_count = cursor.read_default_count()?;
        let offset = cursor.read_default_count()?;
        let actual_count = cursor.read_default_count()?;
        if actual_count == 0 {
            return Err("Invalid wchar string: actual_count must be at least 1".into());
        }
        if offset != 0 {
            return Err(format!("Invalid wchar string offset: {}", offset).into());
        }
        if actual_count > max_count {
            return Err(format!(
                "Invalid wchar string: actual_count {} exceeds max_count {}",
                actual_count, max_count
            )
            .into());
        }

        let capacity = usize::try_from(actual_count - 1)
            .map_err(|_| format!("Wchar string count {} exceeds usize::MAX", actual_count))?;
        let mut units = Vec::with_capacity(capacity);
        for index in 0..actual_count {
            let unit = u16::deserialize(cursor)?;
            if index == actual_count - 1 {
                if unit != 0 {
                    return Err("Invalid wchar string: missing NULL terminator".into());
                }
            } else {
                units.push(unit);
            }
        }

        String::from_utf16(&units)
            .map(Self)
            .map_err(|err| format!("Invalid UTF-16 NDR string: {}", err).into())
    }
}

// ========== Varying String ==========

/// Serializes a string as a varying NDR string.
///
/// # NDR Format
/// - offset (u32): typically 0 (index of first character)
/// - actual_count (u32): number of characters INCLUDING NULL terminator
/// - The characters themselves (including NULL terminator at the end)
///
/// # Note
/// The actual_count must be at least 1 (for the terminator).
/// The offset is usually 0 for simple strings.
pub fn serialize_varying_string(cursor: &mut NdrCursor, offset: u32, s: &str) -> NdrResult<()> {
    // Ensure string is ASCII only
    if !s.is_ascii() {
        return Err(format!(
            "Cannot serialize non-ASCII string '{}': NDR strings only support ASCII",
            s
        )
        .into());
    }

    // actual_count = length of string + 1 (for NULL terminator)
    let actual_count = (s.len() + 1) as u64;

    // Serialize metadata
    cursor.write_count(u64::from(offset))?;
    cursor.write_count(actual_count)?;

    // Serialize characters (as u8 using char serialization)
    for ch in s.chars() {
        ch.serialize(cursor)?;
    }

    // Serialize NULL terminator (as u8 with value 0)
    0u8.serialize(cursor)?;

    Ok(())
}

/// Deserializes a varying NDR string.
///
/// # Returns
/// The deserialized string (without the NULL terminator)
pub fn deserialize_varying_string(cursor: &mut NdrCursor) -> NdrResult<String> {
    // Read metadata
    let _offset = cursor.read_default_count()?;
    let actual_count = cursor.read_default_count()?;

    if actual_count == 0 {
        return Err("Invalid string: actual_count must be at least 1".into());
    }

    // Read actual_count characters (including NULL terminator)
    let capacity = usize::try_from(actual_count)
        .map_err(|_| format!("String count {} exceeds usize::MAX", actual_count))?;
    let mut chars = Vec::with_capacity(capacity);
    for _ in 0..actual_count {
        chars.push(char::deserialize(cursor)?);
    }

    // The last character should be NULL terminator
    if let Some(&last) = chars.last() {
        if last != '\0' {
            return Err(format!(
                "Invalid string: expected NULL terminator, got '{}' (U+{:04X})",
                last, last as u32
            )
            .into());
        }
    }

    // Remove the NULL terminator and collect into String
    chars.truncate(chars.len() - 1);
    Ok(chars.into_iter().collect())
}

// ========== Conformant-Varying String ==========

/// Serializes a string as a conformant-varying NDR string.
///
/// # NDR Format
/// - max_count (u32): maximum number of characters (including NULL)
/// - offset (u32): typically 0
/// - actual_count (u32): number of characters INCLUDING NULL terminator
/// - The characters themselves (including NULL terminator at the end)
pub fn serialize_conformant_varying_string(
    cursor: &mut NdrCursor,
    max_count: u64,
    offset: u64,
    s: &str,
) -> NdrResult<()> {
    if !s.is_ascii() {
        return Err(format!(
            "Cannot serialize non-ASCII string '{}': NDR strings only support ASCII",
            s
        )
        .into());
    }

    let actual_count = (s.len() + 1) as u64;

    if actual_count > max_count {
        return Err(format!(
            "String length {} + 1 exceeds max_count {}",
            s.len(),
            max_count
        )
        .into());
    }

    // Serialize metadata
    cursor.write_count(max_count)?;
    cursor.write_count(offset)?;
    cursor.write_count(actual_count)?;

    // Serialize characters
    for ch in s.chars() {
        ch.serialize(cursor)?;
    }

    // Serialize NULL terminator
    0u8.serialize(cursor)?;

    Ok(())
}

/// Deserializes a conformant-varying NDR string.
pub fn deserialize_conformant_varying_string(cursor: &mut NdrCursor) -> NdrResult<String> {
    // Read metadata
    let _max_count = cursor.read_default_count()?;
    let _offset = cursor.read_default_count()?;
    let actual_count = cursor.read_default_count()?;

    if actual_count == 0 {
        return Err("Invalid string: actual_count must be at least 1".into());
    }

    // Read actual_count characters (including NULL terminator)
    let capacity = usize::try_from(actual_count)
        .map_err(|_| format!("String count {} exceeds usize::MAX", actual_count))?;
    let mut chars = Vec::with_capacity(capacity);
    for _ in 0..actual_count {
        chars.push(char::deserialize(cursor)?);
    }

    // Verify NULL terminator
    if let Some(&last) = chars.last() {
        if last != '\0' {
            return Err("Invalid string: missing NULL terminator".into());
        }
    }

    // Remove NULL terminator
    chars.truncate(chars.len() - 1);
    Ok(chars.into_iter().collect())
}

// ========== Binary String (vector of octets with NULL terminator) ==========

/// Serializes bytes as a varying string (where elements are octets, not chars).
pub fn serialize_varying_octet_string(
    cursor: &mut NdrCursor,
    offset: u32,
    data: &[u8],
) -> NdrResult<()> {
    let actual_count = (data.len() + 1) as u64;

    cursor.write_count(u64::from(offset))?;
    cursor.write_count(actual_count)?;

    cursor.write_bytes(data)?;
    cursor.write_u8(0)?; // NULL terminator

    Ok(())
}

pub fn deserialize_varying_octet_string(cursor: &mut NdrCursor) -> NdrResult<Vec<u8>> {
    let _offset = cursor.read_default_count()?;
    let actual_count = cursor.read_default_count()?;

    if actual_count == 0 {
        return Err("Invalid octet string: actual_count must be at least 1".into());
    }

    let data_len = usize::try_from(actual_count - 1)
        .map_err(|_| format!("Octet string count {} exceeds usize::MAX", actual_count))?;
    let mut data = vec![0u8; data_len];

    for item in data.iter_mut().take(data_len) {
        *item = cursor.read_u8()?;
    }

    // Read and verify NULL terminator
    let terminator = cursor.read_u8()?;
    if terminator != 0 {
        return Err("Invalid octet string: missing NULL terminator".into());
    }

    Ok(data)
}

// ========== Convenience trait for String ==========

/// Extension trait for String to serialize as NDR varying string
pub trait NdrStringExt {
    fn serialize_varying(&self, cursor: &mut NdrCursor, offset: u32) -> NdrResult<()>;
    fn deserialize_varying(cursor: &mut NdrCursor) -> NdrResult<String>;
}

impl NdrStringExt for String {
    fn serialize_varying(&self, cursor: &mut NdrCursor, offset: u32) -> NdrResult<()> {
        serialize_varying_string(cursor, offset, self)
    }

    fn deserialize_varying(cursor: &mut NdrCursor) -> NdrResult<String> {
        deserialize_varying_string(cursor)
    }
}

impl NdrStringExt for str {
    fn serialize_varying(&self, cursor: &mut NdrCursor, offset: u32) -> NdrResult<()> {
        serialize_varying_string(cursor, offset, self)
    }

    fn deserialize_varying(_cursor: &mut NdrCursor) -> NdrResult<String> {
        Err("Cannot deserialize into &str, use String instead".into())
    }
}

// ========== Direct String serialization (for use with pointers) ==========

impl NdrSerialize for String {
    fn serialize(&self, cursor: &mut NdrCursor) -> NdrResult<()> {
        // Serialize as varying string with offset 0
        serialize_varying_string(cursor, 0, self)
    }
}

impl NdrDeserialize for String {
    fn deserialize(cursor: &mut NdrCursor) -> NdrResult<Self> {
        deserialize_varying_string(cursor)
    }
}

impl NdrSerialize for &str {
    fn serialize(&self, cursor: &mut NdrCursor) -> NdrResult<()> {
        serialize_varying_string(cursor, 0, self)
    }
}

#[cfg(test)]
mod string_impl_tests {
    use super::*;
    use crate::core::NdrCursor;
    use crate::drep::DataRepresentation;

    fn create_cursor(buffer: &mut [u8]) -> NdrCursor<'_> {
        NdrCursor::new(buffer, DataRepresentation::windows_default())
    }

    #[test]
    fn test_string_serialize() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_cursor(&mut buffer);

        let original = "Hello".to_string();
        original.serialize(&mut cursor).unwrap();

        cursor.reset_position();
        let deserialized = String::deserialize(&mut cursor).unwrap();

        assert_eq!(original, deserialized);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::NdrCursor;
    use crate::drep::{DataRepresentation, TransferSyntax};

    fn create_cursor(buffer: &mut [u8]) -> NdrCursor<'_> {
        NdrCursor::new(buffer, DataRepresentation::windows_default())
    }

    #[test]
    fn test_serialize_varying_string() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_cursor(&mut buffer);

        let s = "Hello";
        serialize_varying_string(&mut cursor, 0, s).unwrap();

        // Verify by deserializing
        cursor.reset_position();
        let deserialized = deserialize_varying_string(&mut cursor).unwrap();

        assert_eq!(s, deserialized);
    }

    #[test]
    fn test_ndr_wstring_round_trip() {
        let original = NdrWString::new("Server");
        let mut cursor = NdrCursor::new_writer(DataRepresentation::windows_default());

        original.serialize(&mut cursor).unwrap();
        let bytes = cursor.into_inner();
        let mut read_cursor = NdrCursor::from_bytes(&bytes, DataRepresentation::windows_default());
        let decoded = NdrWString::deserialize(&mut read_cursor).unwrap();

        assert_eq!(original, decoded);
    }

    #[test]
    fn test_ndr64_wstring_wire_format() {
        let original = NdrWString::new("A");
        let mut cursor = NdrCursor::new_writer_with_syntax(
            DataRepresentation::windows_default(),
            TransferSyntax::Ndr64,
        );

        original.serialize(&mut cursor).unwrap();

        assert_eq!(
            cursor.into_inner(),
            vec![
                2, 0, 0, 0, 0, 0, 0, 0, // max_count
                0, 0, 0, 0, 0, 0, 0, 0, // offset
                2, 0, 0, 0, 0, 0, 0, 0, // actual_count
                0x41, 0x00, 0x00, 0x00,
            ]
        );
    }

    #[test]
    fn test_empty_string() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_cursor(&mut buffer);

        let s = "";
        serialize_varying_string(&mut cursor, 0, s).unwrap();

        cursor.reset_position();
        let deserialized = deserialize_varying_string(&mut cursor).unwrap();

        assert_eq!(s, deserialized);
    }

    #[test]
    fn test_non_ascii_string_error() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_cursor(&mut buffer);

        let s = "héllo"; // non-ASCII
        let result = serialize_varying_string(&mut cursor, 0, s);

        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("non-ASCII"));
    }

    #[test]
    fn test_string_with_spaces() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_cursor(&mut buffer);

        let s = "Hello World!";
        serialize_varying_string(&mut cursor, 0, s).unwrap();

        cursor.reset_position();
        let deserialized = deserialize_varying_string(&mut cursor).unwrap();

        assert_eq!(s, deserialized);
    }

    #[test]
    fn test_conformant_varying_string() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_cursor(&mut buffer);

        let max_count = 20u64;
        let offset = 0u64;
        let s = "Hello";

        serialize_conformant_varying_string(&mut cursor, max_count, offset, s).unwrap();

        cursor.reset_position();
        let deserialized = deserialize_conformant_varying_string(&mut cursor).unwrap();

        assert_eq!(s, deserialized);
    }

    #[test]
    fn test_conformant_varying_string_too_long() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_cursor(&mut buffer);

        let max_count = 5u64; // Too small for "Hello" (5 chars + NULL = 6)
        let offset = 0u64;
        let s = "Hello";

        let result = serialize_conformant_varying_string(&mut cursor, max_count, offset, s);

        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("exceeds max_count"));
    }

    #[test]
    fn test_octet_string() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_cursor(&mut buffer);

        let data = vec![0xDE, 0xAD, 0xBE, 0xEF];
        serialize_varying_octet_string(&mut cursor, 0, &data).unwrap();

        cursor.reset_position();
        let deserialized = deserialize_varying_octet_string(&mut cursor).unwrap();

        assert_eq!(data, deserialized);
    }

    #[test]
    fn test_round_trip_multiple_strings() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_cursor(&mut buffer);

        let strings = ["Foo", "Bar", "Baz", "Long string with spaces"];

        for s in &strings {
            serialize_varying_string(&mut cursor, 0, s).unwrap();
        }

        cursor.reset_position();

        let mut deserialized = Vec::new();
        for _ in 0..strings.len() {
            deserialized.push(deserialize_varying_string(&mut cursor).unwrap());
        }

        assert_eq!(strings.as_slice(), deserialized.as_slice());
    }

    #[test]
    fn test_string_with_special_characters() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_cursor(&mut buffer);

        let s = "ABC123!@#$%^&*()";
        serialize_varying_string(&mut cursor, 0, s).unwrap();

        cursor.reset_position();
        let deserialized = deserialize_varying_string(&mut cursor).unwrap();

        assert_eq!(s, deserialized);
    }
}
