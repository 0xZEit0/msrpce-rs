//! NDR Floating-point types serialization/deserialization
//!
//! According to the NDR specification, floating-point numbers support
//! four different formats: IEEE, VAX, Cray, and IBM.
//! This implementation currently supports IEEE fully, with placeholders
//! for other formats.

use crate::core::{NdrCursor, NdrDeserialize, NdrSerialize};
use crate::drep::FloatFormat;

impl NdrSerialize for f32 {
    fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
        cursor.align(4)?;

        match cursor.drep().float_format {
            FloatFormat::Ieee => cursor.write_f32(*self),
            FloatFormat::Vax => Err("VAX float format not yet implemented".to_string()),
            FloatFormat::Cray => Err("Cray float format not yet implemented".to_string()),
            FloatFormat::Ibm => Err("IBM float format not yet implemented".to_string()),
        }
    }
}

impl NdrDeserialize for f32 {
    fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
        cursor.align(4)?;

        match cursor.drep().float_format {
            FloatFormat::Ieee => cursor.read_f32(),
            FloatFormat::Vax => Err("VAX float format not yet implemented".to_string()),
            FloatFormat::Cray => Err("Cray float format not yet implemented".to_string()),
            FloatFormat::Ibm => Err("IBM float format not yet implemented".to_string()),
        }
    }
}

impl NdrSerialize for f64 {
    fn serialize(&self, cursor: &mut NdrCursor) -> Result<(), String> {
        cursor.align(8)?;

        match cursor.drep().float_format {
            FloatFormat::Ieee => cursor.write_f64(*self),
            FloatFormat::Vax => Err("VAX float format not yet implemented".to_string()),
            FloatFormat::Cray => Err("Cray float format not yet implemented".to_string()),
            FloatFormat::Ibm => Err("IBM float format not yet implemented".to_string()),
        }
    }
}

impl NdrDeserialize for f64 {
    fn deserialize(cursor: &mut NdrCursor) -> Result<Self, String> {
        cursor.align(8)?;

        match cursor.drep().float_format {
            FloatFormat::Ieee => cursor.read_f64(),
            FloatFormat::Vax => Err("VAX float format not yet implemented".to_string()),
            FloatFormat::Cray => Err("Cray float format not yet implemented".to_string()),
            FloatFormat::Ibm => Err("IBM float format not yet implemented".to_string()),
        }
    }
}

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

    #[test]
    fn test_serialize_f32_ieee() {
        let mut buffer = [0u8; 4];
        let mut cursor = create_test_cursor(&mut buffer, ByteOrder::Little);

        let value = 3.14159f32;
        value.serialize(&mut cursor).unwrap();

        let result = f32::from_le_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]);
        assert!((value - result).abs() < 0.0001);
    }

    #[test]
    fn test_round_trip_f32() {
        let values = [0.0, 1.0, -1.0, 3.14159, 2.71828];

        for &original in &values {
            let mut buffer = [0u8; 4];
            let mut cursor = create_test_cursor(&mut buffer, ByteOrder::Little);

            original.serialize(&mut cursor).unwrap();
            cursor.reset_position();
            let deserialized = f32::deserialize(&mut cursor).unwrap();

            assert!((original - deserialized).abs() < 1e-6);
        }
    }

    #[test]
    fn test_endianness_f32() {
        let mut buf_le = [0u8; 4];
        let mut cursor_le = create_test_cursor(&mut buf_le, ByteOrder::Little);
        1.0f32.serialize(&mut cursor_le).unwrap();

        let mut buf_be = [0u8; 4];
        let mut cursor_be = create_test_cursor(&mut buf_be, ByteOrder::Big);
        1.0f32.serialize(&mut cursor_be).unwrap();

        // Les bytes doivent être différents
        assert_ne!(buf_le, buf_be);

        // Mais la valeur doit être la même après désérialisation
        let drep_le = DataRepresentation {
            byte_order: ByteOrder::Little,
            char_format: CharFormat::Ascii,
            float_format: FloatFormat::Ieee,
        };
        let mut cursor_le_read = NdrCursor::new(&mut buf_le, drep_le);
        let val_le = f32::deserialize(&mut cursor_le_read).unwrap();

        let drep_be = DataRepresentation {
            byte_order: ByteOrder::Big,
            char_format: CharFormat::Ascii,
            float_format: FloatFormat::Ieee,
        };
        let mut cursor_be_read = NdrCursor::new(&mut buf_be, drep_be);
        let val_be = f32::deserialize(&mut cursor_be_read).unwrap();

        assert_eq!(val_le, val_be);
    }
}
