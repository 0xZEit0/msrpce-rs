//! Data Representation (DREP) format label
//!
//! The DREP field is a 4-byte array that specifies the data representation
//! formats used in the NDR stream.

use crate::error::NdrResult;

/// Byte order (endianness) for integers and floats
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ByteOrder {
    Big,    // Big-endian (most significant byte first)
    Little, // Little-endian (least significant byte first)
}

/// Character encoding format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharFormat {
    Ascii,  // ASCII character encoding
    Ebcdic, // EBCDIC character encoding
}

/// Floating-point number format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FloatFormat {
    Ieee, // IEEE 754 standard
    Vax,  // VAX F_floating and G_floating
    Cray, // Cray floating-point format
    Ibm,  // IBM System/370 format
}

/// Data Representation format label
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DataRepresentation {
    pub byte_order: ByteOrder,
    pub char_format: CharFormat,
    pub float_format: FloatFormat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferSyntax {
    Ndr32,
    Ndr64,
}

impl DataRepresentation {
    /// Creates a new DataRepresentation from the 4-byte format label
    ///
    /// The format label is defined by DCE/RPC C706 section 14.1 and used by
    /// MS-RPCE PDUs. Byte 0 stores integer endianness, byte 1 character
    /// format, byte 2 floating-point format, and byte 3 is reserved.
    ///
    /// Windows NDR32/NDR64 commonly uses `[0x10, 0x00, 0x00, 0x00]`:
    /// little-endian integers, ASCII chars, IEEE floats.
    pub fn from_bytes(bytes: [u8; 4]) -> NdrResult<Self> {
        if bytes[3] != 0 {
            return Err(format!("Reserved DREP byte must be zero: got {}", bytes[3]).into());
        }

        let byte_order = match bytes[0] {
            0x00 => ByteOrder::Big,
            0x10 => ByteOrder::Little,
            v => return Err(format!("Invalid integer byte order value: 0x{v:02X}").into()),
        };

        let char_format = match bytes[1] {
            0x00 => CharFormat::Ascii,
            0x01 => CharFormat::Ebcdic,
            v => return Err(format!("Invalid character format value: {}", v).into()),
        };

        let float_format = match bytes[2] {
            0x00 => FloatFormat::Ieee,
            0x01 => FloatFormat::Vax,
            0x02 => FloatFormat::Cray,
            0x03 => FloatFormat::Ibm,
            v => return Err(format!("Invalid floating-point format value: {}", v).into()),
        };

        Ok(DataRepresentation {
            byte_order,
            char_format,
            float_format,
        })
    }

    /// Returns the default Windows/PC representation (little-endian, ASCII, IEEE)
    pub fn windows_default() -> Self {
        Self {
            byte_order: ByteOrder::Little,
            char_format: CharFormat::Ascii,
            float_format: FloatFormat::Ieee,
        }
    }

    /// Returns the 4-byte format label
    pub fn to_bytes(&self) -> [u8; 4] {
        [
            match self.byte_order {
                ByteOrder::Big => 0x00,
                ByteOrder::Little => 0x10,
            },
            match self.char_format {
                CharFormat::Ascii => 0x00,
                CharFormat::Ebcdic => 0x01,
            },
            match self.float_format {
                FloatFormat::Ieee => 0x00,
                FloatFormat::Vax => 0x01,
                FloatFormat::Cray => 0x02,
                FloatFormat::Ibm => 0x03,
            },
            0x00,
        ]
    }

    pub fn is_ndr64_compatible(&self) -> bool {
        matches!(self.byte_order, ByteOrder::Little)
            && matches!(self.char_format, CharFormat::Ascii)
            && matches!(self.float_format, FloatFormat::Ieee)
    }
}

impl Default for DataRepresentation {
    fn default() -> Self {
        Self::windows_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_windows_drep() {
        let bytes = [0x10, 0x00, 0x00, 0x00];
        let drep = DataRepresentation::from_bytes(bytes).unwrap();
        assert_eq!(drep.byte_order, ByteOrder::Little);
        assert_eq!(drep.char_format, CharFormat::Ascii);
        assert_eq!(drep.float_format, FloatFormat::Ieee);
    }

    #[test]
    fn test_big_endian_drep() {
        let bytes = [0x00, 0x00, 0x00, 0x00];
        let drep = DataRepresentation::from_bytes(bytes).unwrap();
        assert_eq!(drep.byte_order, ByteOrder::Big);
        assert_eq!(drep.char_format, CharFormat::Ascii);
    }

    #[test]
    fn test_ebcdic_drep() {
        let bytes = [0x00, 0x01, 0x00, 0x00];
        let drep = DataRepresentation::from_bytes(bytes).unwrap();
        assert_eq!(drep.char_format, CharFormat::Ebcdic);
    }

    #[test]
    fn test_round_trip() {
        let original = DataRepresentation::windows_default();
        let bytes = original.to_bytes();
        let decoded = DataRepresentation::from_bytes(bytes).unwrap();
        assert_eq!(original.byte_order, decoded.byte_order);
        assert_eq!(original.char_format, decoded.char_format);
        assert_eq!(original.float_format, decoded.float_format);
    }

    #[test]
    fn test_vax_float_does_not_overlap_little_endian() {
        let drep = DataRepresentation {
            byte_order: ByteOrder::Little,
            char_format: CharFormat::Ascii,
            float_format: FloatFormat::Vax,
        };

        assert_eq!(drep.to_bytes(), [0x10, 0x00, 0x01, 0x00]);
        assert_eq!(
            DataRepresentation::from_bytes(drep.to_bytes()).unwrap(),
            drep
        );
    }

    #[test]
    fn test_invalid_drep_rejected() {
        assert!(DataRepresentation::from_bytes([0x11, 0, 0, 0]).is_err());
        assert!(DataRepresentation::from_bytes([0x10, 0, 0, 1]).is_err());
    }
}
