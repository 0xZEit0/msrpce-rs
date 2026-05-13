//! API haut niveau pour NDR

use crate::core::{NdrCursor, NdrDeserialize, NdrSerialize};
use crate::drep::{DataRepresentation, TransferSyntax};
use crate::error::{NdrError, NdrResult};

/// Point d'entrée principal pour la sérialisation/désérialisation NDR
#[derive(Debug, Clone)]
pub struct Ndr {
    drep: DataRepresentation,
    syntax: TransferSyntax,
}

impl Ndr {
    pub fn new() -> Self {
        Self {
            drep: DataRepresentation::windows_default(),
            syntax: TransferSyntax::Ndr32,
        }
    }

    pub fn new_ndr64() -> Self {
        Self {
            drep: DataRepresentation::windows_default(),
            syntax: TransferSyntax::Ndr64,
        }
    }

    pub fn with_syntax(syntax: TransferSyntax) -> Self {
        Self {
            drep: DataRepresentation::windows_default(),
            syntax,
        }
    }

    pub fn with_drep(drep: DataRepresentation) -> Self {
        Self {
            drep,
            syntax: TransferSyntax::Ndr32,
        }
    }

    pub fn with_drep_and_syntax(drep: DataRepresentation, syntax: TransferSyntax) -> Self {
        Self { drep, syntax }
    }

    fn validate_syntax(&self) -> NdrResult<()> {
        if matches!(self.syntax, TransferSyntax::Ndr64) && !self.drep.is_ndr64_compatible() {
            return Err(NdrError::InvalidTransferSyntaxDrep {
                syntax: "NDR64",
                drep: self.drep.to_bytes(),
            });
        }
        Ok(())
    }

    pub fn serialize<T: NdrSerialize>(&self, value: &T) -> NdrResult<Vec<u8>> {
        self.validate_syntax()?;
        let mut cursor = NdrCursor::new_writer_with_syntax(self.drep, self.syntax);
        value.serialize(&mut cursor)?;
        cursor.flush_deferred()?;
        Ok(cursor.into_inner())
    }

    pub fn serialize_into<T: NdrSerialize>(
        &self,
        value: &T,
        buffer: &mut Vec<u8>,
    ) -> NdrResult<()> {
        self.validate_syntax()?;
        let mut cursor = NdrCursor::new_writer_with_syntax(self.drep, self.syntax);
        value.serialize(&mut cursor)?;
        cursor.flush_deferred()?;
        buffer.extend_from_slice(&cursor.into_inner());
        Ok(())
    }

    pub fn deserialize<T: NdrDeserialize>(&self, bytes: &[u8]) -> NdrResult<T> {
        self.validate_syntax()?;
        let mut cursor = NdrCursor::from_bytes_with_syntax(bytes, self.drep, self.syntax);
        let result = T::deserialize(&mut cursor)?;

        if cursor.remaining() > 0 {
            return Err(crate::error::NdrError::Other(format!(
                "{} bytes remaining after deserialization",
                cursor.remaining()
            )));
        }

        Ok(result)
    }

    pub fn drep(&self) -> &DataRepresentation {
        &self.drep
    }

    pub fn syntax(&self) -> TransferSyntax {
        self.syntax
    }
}

impl Default for Ndr {
    fn default() -> Self {
        Self::new()
    }
}

pub fn to_ndr<T: NdrSerialize>(value: &T) -> NdrResult<Vec<u8>> {
    Ndr::new().serialize(value)
}

pub fn from_ndr<T: NdrDeserialize>(bytes: &[u8]) -> NdrResult<T> {
    Ndr::new().deserialize(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn high_level_serialize_allocates_output() {
        let bytes = Ndr::new().serialize(&0x1234_5678u32).unwrap();
        assert_eq!(bytes, vec![0x78, 0x56, 0x34, 0x12]);
    }

    #[test]
    fn deserialize_rejects_trailing_bytes() {
        let result = Ndr::new().deserialize::<u32>(&[1, 0, 0, 0, 0]);
        assert!(result.is_err());
    }

    #[test]
    fn ndr64_high_level_uses_same_traits() {
        let bytes = Ndr::new_ndr64().serialize(&0x1234_5678u32).unwrap();
        assert_eq!(bytes, vec![0x78, 0x56, 0x34, 0x12]);
    }
}
