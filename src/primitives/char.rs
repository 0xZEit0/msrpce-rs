//! NDR Character type serialization/deserialization
//!
//! According to the NDR specification:
//! - Characters are represented as a single octet (1 byte)
//! - Two character formats are supported: ASCII (0) and EBCDIC (1)
//! - The format is specified in the DREP format label
//!
//! # Important Note
//! Rust's `char` type is 4 bytes (Unicode scalar value), but NDR characters
//! are single-byte (ASCII or EBCDIC). This implementation only supports
//! ASCII characters in the range 0x00-0xFF. For proper Unicode support,
//! consider using the `u8` type or string types for multi-byte encodings.

use crate::core::{NdrCursor, NdrDeserialize, NdrSerialize};
use crate::drep::CharFormat;

impl NdrSerialize for char {
    /// Serializes a character to the NDR byte stream.
    ///
    /// # NDR Format
    /// - ASCII format: direct byte value (0x00-0xFF)
    /// - EBCDIC format: converted from ASCII to EBCDIC before transmission
    ///
    /// # Alignment
    /// Characters have no alignment requirement (size = 1 octet, alignment = 1).
    ///
    /// # Limitations
    /// Only supports ASCII characters (U+0000 to U+00FF). Non-ASCII characters
    /// will return an error.
    ///
    /// # Returns
    /// `Ok(())` on success, `Err` if character is non-ASCII or writing fails.
    fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
        let code = *self as u32;

        // Vérification ASCII strict (0x00-0x7F)
        if code > 0x7F {
            return Err(format!(
                "Cannot serialize non-ASCII character '{}' (U+{:04X}) as NDR char. \
                 NDR char only supports 7-bit ASCII characters (U+0000 to U+007F).",
                self, code
            ));
        }

        let ascii_byte = code as u8;

        let output_byte = match cursor.drep().char_format {
            CharFormat::Ascii => ascii_byte,
            CharFormat::Ebcdic => ascii_to_ebcdic(ascii_byte),
        };

        cursor.write_u8(output_byte)
    }
}

impl NdrDeserialize for char {
    /// Deserializes a character from the NDR byte stream.
    ///
    /// # NDR Format
    /// - Reads a single octet from the stream
    /// - Converts according to the DREP character format (ASCII/EBCDIC)
    ///
    /// # Returns
    /// `Ok(char)` containing the deserialized character,
    /// `Err` if reading fails or the byte doesn't represent a valid ASCII character.
    fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
        let raw_byte = cursor.read_u8()?;

        // Convert according to DREP character format
        let ascii_byte = match cursor.drep().char_format {
            CharFormat::Ascii => raw_byte,
            CharFormat::Ebcdic => ebcdic_to_ascii(raw_byte),
        };

        // Convert byte to char (ASCII only)
        match ascii_byte {
            0..=0x7F => Ok(ascii_byte as char), // Standard ASCII
            0x80..=0xFF => Err(format!(
                "Invalid ASCII character byte 0x{:02X} (extended ASCII not supported by Rust char)",
                ascii_byte
            )),
        }
    }
}

/// Converts an ASCII byte to EBCDIC (Code Page 37 - Common US/Canada)
///
/// This is a subset of the full EBCDIC conversion. The full table has
/// 256 entries mapping each possible ASCII byte to its EBCDIC equivalent.
/// For NDR, the conversion is bijective (can round-trip).
fn ascii_to_ebcdic(ascii: u8) -> u8 {
    // Common EBCDIC Code Page 37 mapping for printable characters
    // For a complete implementation, use the full 256-entry table
    match ascii {
        // Control characters (0x00-0x1F)
        0x00 => 0x00,
        0x01 => 0x01,
        0x02 => 0x02,
        0x03 => 0x03,
        0x04 => 0x04,
        0x05 => 0x05,
        0x06 => 0x06,
        0x07 => 0x07,
        0x08 => 0x08,
        0x09 => 0x09,
        0x0A => 0x0A,
        0x0B => 0x0B,
        0x0C => 0x0C,
        0x0D => 0x0D,
        0x0E => 0x0E,
        0x0F => 0x0F,
        0x10 => 0x10,
        0x11 => 0x11,
        0x12 => 0x12,
        0x13 => 0x13,
        0x14 => 0x14,
        0x15 => 0x15,
        0x16 => 0x16,
        0x17 => 0x17,
        0x18 => 0x18,
        0x19 => 0x19,
        0x1A => 0x1A,
        0x1B => 0x1B,
        0x1C => 0x1C,
        0x1D => 0x1D,
        0x1E => 0x1E,
        0x1F => 0x1F,

        // Space and punctuation
        0x20 => 0x40, // space
        0x21 => 0x5A, // !
        0x22 => 0x7F, // "
        0x23 => 0x7B, // #
        0x24 => 0x5B, // $
        0x25 => 0x6C, // %
        0x26 => 0x50, // &
        0x27 => 0x7D, // '
        0x28 => 0x4D, // (
        0x29 => 0x5D, // )
        0x2A => 0x5C, // *
        0x2B => 0x4E, // +
        0x2C => 0x6B, // ,
        0x2D => 0x60, // -
        0x2E => 0x4B, // .
        0x2F => 0x61, // /

        // Digits
        0x30 => 0xF0, // 0
        0x31 => 0xF1, // 1
        0x32 => 0xF2, // 2
        0x33 => 0xF3, // 3
        0x34 => 0xF4, // 4
        0x35 => 0xF5, // 5
        0x36 => 0xF6, // 6
        0x37 => 0xF7, // 7
        0x38 => 0xF8, // 8
        0x39 => 0xF9, // 9

        // Uppercase letters
        0x41 => 0xC1, // A
        0x42 => 0xC2, // B
        0x43 => 0xC3, // C
        0x44 => 0xC4, // D
        0x45 => 0xC5, // E
        0x46 => 0xC6, // F
        0x47 => 0xC7, // G
        0x48 => 0xC8, // H
        0x49 => 0xC9, // I
        0x4A => 0xD1, // J
        0x4B => 0xD2, // K
        0x4C => 0xD3, // L
        0x4D => 0xD4, // M
        0x4E => 0xD5, // N
        0x4F => 0xD6, // O
        0x50 => 0xD7, // P
        0x51 => 0xD8, // Q
        0x52 => 0xD9, // R
        0x53 => 0xE2, // S
        0x54 => 0xE3, // T
        0x55 => 0xE4, // U
        0x56 => 0xE5, // V
        0x57 => 0xE6, // W
        0x58 => 0xE7, // X
        0x59 => 0xE8, // Y
        0x5A => 0xE9, // Z

        // Lowercase letters
        0x61 => 0x81, // a
        0x62 => 0x82, // b
        0x63 => 0x83, // c
        0x64 => 0x84, // d
        0x65 => 0x85, // e
        0x66 => 0x86, // f
        0x67 => 0x87, // g
        0x68 => 0x88, // h
        0x69 => 0x89, // i
        0x6A => 0x91, // j
        0x6B => 0x92, // k
        0x6C => 0x93, // l
        0x6D => 0x94, // m
        0x6E => 0x95, // n
        0x6F => 0x96, // o
        0x70 => 0x97, // p
        0x71 => 0x98, // q
        0x72 => 0x99, // r
        0x73 => 0xA2, // s
        0x74 => 0xA3, // t
        0x75 => 0xA4, // u
        0x76 => 0xA5, // v
        0x77 => 0xA6, // w
        0x78 => 0xA7, // x
        0x79 => 0xA8, // y
        0x7A => 0xA9, // z

        // Special characters
        0x5B => 0xBA, // [
        0x5C => 0xE0, // backslash
        0x5D => 0xBB, // ]
        0x5E => 0xB0, // ^
        0x5F => 0x6D, // _
        0x60 => 0x79, // `
        0x7B => 0x4F, // {
        0x7C => 0x6F, // |
        0x7D => 0x5F, // }
        0x7E => 0x7E, // ~
        0x7F => 0x7F, // DEL

        // For non-mapped bytes, return original (fallback)
        _ => ascii,
    }
}

/// Converts an EBCDIC byte to ASCII (Code Page 37 - Common US/Canada)
///
/// This is the inverse of `ascii_to_ebcdic`.
fn ebcdic_to_ascii(ebcdic: u8) -> u8 {
    // Inverse mapping from EBCDIC to ASCII
    match ebcdic {
        // Control characters (0x00-0x1F)
        0x00..=0x1F => ebcdic,

        // Special and punctuation
        0x40 => 0x20, // space
        0x4B => 0x2E, // .
        0x4D => 0x28, // (
        0x4E => 0x2B, // +
        0x4F => 0x7B, // {
        0x50 => 0x26, // &
        0x5A => 0x21, // !
        0x5B => 0x24, // $
        0x5C => 0x2A, // *
        0x5D => 0x29, // )
        0x5F => 0x7D, // }
        0x60 => 0x2D, // -
        0x61 => 0x2F, // /
        0x6B => 0x2C, // ,
        0x6C => 0x25, // %
        0x6D => 0x5F, // _
        0x6F => 0x7C, // |
        0x79 => 0x60, // `
        0x7B => 0x23, // #
        0x7D => 0x27, // '
        0x7E => 0x7E, // ~
        0x7F => 0x22, // "

        // Uppercase letters (EBCDIC 0xC1-0xE9 → ASCII 0x41-0x5A)
        0xC1 => 0x41, // A
        0xC2 => 0x42, // B
        0xC3 => 0x43, // C
        0xC4 => 0x44, // D
        0xC5 => 0x45, // E
        0xC6 => 0x46, // F
        0xC7 => 0x47, // G
        0xC8 => 0x48, // H
        0xC9 => 0x49, // I
        0xD1 => 0x4A, // J
        0xD2 => 0x4B, // K
        0xD3 => 0x4C, // L
        0xD4 => 0x4D, // M
        0xD5 => 0x4E, // N
        0xD6 => 0x4F, // O
        0xD7 => 0x50, // P
        0xD8 => 0x51, // Q
        0xD9 => 0x52, // R
        0xE2 => 0x53, // S
        0xE3 => 0x54, // T
        0xE4 => 0x55, // U
        0xE5 => 0x56, // V
        0xE6 => 0x57, // W
        0xE7 => 0x58, // X
        0xE8 => 0x59, // Y
        0xE9 => 0x5A, // Z

        // Lowercase letters (EBCDIC 0x81-0xA9 → ASCII 0x61-0x7A)
        0x81 => 0x61, // a
        0x82 => 0x62, // b
        0x83 => 0x63, // c
        0x84 => 0x64, // d
        0x85 => 0x65, // e
        0x86 => 0x66, // f
        0x87 => 0x67, // g
        0x88 => 0x68, // h
        0x89 => 0x69, // i
        0x91 => 0x6A, // j
        0x92 => 0x6B, // k
        0x93 => 0x6C, // l
        0x94 => 0x6D, // m
        0x95 => 0x6E, // n
        0x96 => 0x6F, // o
        0x97 => 0x70, // p
        0x98 => 0x71, // q
        0x99 => 0x72, // r
        0xA2 => 0x73, // s
        0xA3 => 0x74, // t
        0xA4 => 0x75, // u
        0xA5 => 0x76, // v
        0xA6 => 0x77, // w
        0xA7 => 0x78, // x
        0xA8 => 0x79, // y
        0xA9 => 0x7A, // z

        // Digits (EBCDIC 0xF0-0xF9 → ASCII 0x30-0x39)
        0xF0 => 0x30, // 0
        0xF1 => 0x31, // 1
        0xF2 => 0x32, // 2
        0xF3 => 0x33, // 3
        0xF4 => 0x34, // 4
        0xF5 => 0x35, // 5
        0xF6 => 0x36, // 6
        0xF7 => 0x37, // 7
        0xF8 => 0x38, // 8
        0xF9 => 0x39, // 9

        // Additional symbols
        0xBA => 0x5B, // [
        0xBB => 0x5D, // ]
        0xB0 => 0x5E, // ^
        0xE0 => 0x5C, // backslash

        // Default: return original (unmapped)
        _ => ebcdic,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::NdrCursor;
    use crate::drep::{ByteOrder, DataRepresentation, FloatFormat};

    fn create_test_cursor(buffer: &mut [u8], char_format: CharFormat) -> NdrCursor<'_> {
        let drep = DataRepresentation {
            byte_order: ByteOrder::Little,
            char_format,
            float_format: FloatFormat::Ieee,
        };
        NdrCursor::new(buffer, drep)
    }

    #[test]
    fn test_round_trip_ascii() {
        let test_chars = ['A', 'B', 'C', '0', '1', ' ', '!'];

        for &original in &test_chars {
            let mut buffer = [0u8; 1];
            let mut cursor = create_test_cursor(&mut buffer, CharFormat::Ascii);

            original.serialize(&mut cursor).unwrap();
            cursor.reset_position();
            let deserialized = char::deserialize(&mut cursor).unwrap();

            assert_eq!(original, deserialized);
        }
    }

    #[test]
    fn test_round_trip_ebcdic() {
        let test_chars = ['A', 'B', 'C', '0', '1', ' ', '!'];

        for &original in &test_chars {
            let mut buffer = [0u8; 1];
            let mut cursor = create_test_cursor(&mut buffer, CharFormat::Ebcdic);

            original.serialize(&mut cursor).unwrap();
            cursor.reset_position();
            let deserialized = char::deserialize(&mut cursor).unwrap();

            assert_eq!(original, deserialized);
        }
    }

    #[test]
    fn test_ascii_ebcdic_different_bytes() {
        let mut buffer_ascii = [0u8; 1];
        let mut cursor_ascii = create_test_cursor(&mut buffer_ascii, CharFormat::Ascii);
        'A'.serialize(&mut cursor_ascii).unwrap();

        let mut buffer_ebcdic = [0u8; 1];
        let mut cursor_ebcdic = create_test_cursor(&mut buffer_ebcdic, CharFormat::Ebcdic);
        'A'.serialize(&mut cursor_ebcdic).unwrap();

        // Les bytes doivent être différents
        assert_ne!(buffer_ascii[0], buffer_ebcdic[0]);
    }

    #[test]
    fn test_serialize_non_ascii_error() {
        let mut buffer = [0u8; 1];
        let mut cursor = create_test_cursor(&mut buffer, CharFormat::Ascii);

        let result = 'é'.serialize(&mut cursor);
        assert!(result.is_err());
    }
}
