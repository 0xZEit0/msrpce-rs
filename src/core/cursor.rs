//! NDR cursor for byte position, alignment, reads, writes, and deferrals.

use crate::drep::{ByteOrder, DataRepresentation, TransferSyntax};
use crate::error::{NdrError, NdrResult};

/// Conservative default cap for runtime-sized NDR collections.
///
/// Stub metadata is untrusted input. A malformed conformant array count of
/// `u64::MAX` must fail before attempting to reserve memory.
pub const DEFAULT_MAX_COLLECTION_COUNT: u64 = 1_048_576;

/// Deferred referent bytes queued by embedded pointers.
#[derive(Debug, Clone)]
pub struct DeferredWrite {
    pub data: Vec<u8>,
}

enum CursorStorage<'a> {
    Borrowed(&'a mut [u8]),
    Owned(Vec<u8>),
}

/// Cursor for NDR serialization/deserialization.
///
/// `new` keeps the historical fixed-buffer behavior. The high-level API uses
/// `new_writer`, which grows as bytes are written.
pub struct NdrCursor<'a> {
    storage: CursorStorage<'a>,
    position: usize,
    drep: DataRepresentation,
    syntax: TransferSyntax,
    deferred_queue: Vec<DeferredWrite>,
    write_padding: bool,
}

impl<'a> NdrCursor<'a> {
    pub fn new(buffer: &'a mut [u8], drep: DataRepresentation) -> Self {
        Self {
            storage: CursorStorage::Borrowed(buffer),
            position: 0,
            drep,
            syntax: TransferSyntax::Ndr32,
            deferred_queue: Vec::new(),
            write_padding: true,
        }
    }

    pub fn new_writer(drep: DataRepresentation) -> NdrCursor<'static> {
        Self::new_writer_with_syntax(drep, TransferSyntax::Ndr32)
    }

    pub fn new_with_syntax(
        buffer: &'a mut [u8],
        drep: DataRepresentation,
        syntax: TransferSyntax,
    ) -> Self {
        Self {
            storage: CursorStorage::Borrowed(buffer),
            position: 0,
            drep,
            syntax,
            deferred_queue: Vec::new(),
            write_padding: true,
        }
    }

    pub fn new_writer_with_syntax(
        drep: DataRepresentation,
        syntax: TransferSyntax,
    ) -> NdrCursor<'static> {
        NdrCursor {
            storage: CursorStorage::Owned(Vec::new()),
            position: 0,
            drep,
            syntax,
            deferred_queue: Vec::new(),
            write_padding: true,
        }
    }

    pub fn from_bytes(bytes: &[u8], drep: DataRepresentation) -> NdrCursor<'static> {
        Self::from_bytes_with_syntax(bytes, drep, TransferSyntax::Ndr32)
    }

    pub fn from_bytes_with_syntax(
        bytes: &[u8],
        drep: DataRepresentation,
        syntax: TransferSyntax,
    ) -> NdrCursor<'static> {
        NdrCursor {
            storage: CursorStorage::Owned(bytes.to_vec()),
            position: 0,
            drep,
            syntax,
            deferred_queue: Vec::new(),
            write_padding: false,
        }
    }

    pub fn into_inner(self) -> Vec<u8> {
        match self.storage {
            CursorStorage::Owned(mut buffer) => {
                buffer.truncate(self.position);
                buffer
            }
            CursorStorage::Borrowed(buffer) => buffer[..self.position].to_vec(),
        }
    }

    fn len(&self) -> usize {
        match &self.storage {
            CursorStorage::Borrowed(buffer) => buffer.len(),
            CursorStorage::Owned(buffer) => buffer.len(),
        }
    }

    fn ensure_writable(&mut self, len: usize) -> NdrResult<()> {
        let needed_end = self
            .position
            .checked_add(len)
            .ok_or(NdrError::BufferOverflow {
                position: self.position,
                needed: len,
                capacity: self.len(),
            })?;

        match &mut self.storage {
            CursorStorage::Borrowed(buffer) => {
                if needed_end > buffer.len() {
                    return Err(NdrError::BufferOverflow {
                        position: self.position,
                        needed: len,
                        capacity: buffer.len(),
                    });
                }
            }
            CursorStorage::Owned(buffer) => {
                if needed_end > buffer.len() {
                    buffer.resize(needed_end, 0);
                }
            }
        }

        Ok(())
    }

    pub fn position(&self) -> usize {
        self.position
    }

    pub fn reset_position(&mut self) {
        self.position = 0;
    }

    pub fn set_position(&mut self, pos: usize) {
        assert!(pos <= self.len(), "Position out of bounds");
        self.position = pos;
    }

    pub fn remaining(&self) -> usize {
        self.len().saturating_sub(self.position)
    }

    pub fn drep(&self) -> &DataRepresentation {
        &self.drep
    }

    pub fn drep_mut(&mut self) -> &mut DataRepresentation {
        &mut self.drep
    }

    pub fn syntax(&self) -> TransferSyntax {
        self.syntax
    }

    pub fn is_ndr64(&self) -> bool {
        matches!(self.syntax, TransferSyntax::Ndr64)
    }

    pub fn write_count(&mut self, value: u64) -> NdrResult<()> {
        match self.syntax {
            TransferSyntax::Ndr32 => {
                if value > u32::MAX as u64 {
                    return Err(NdrError::InvalidCount {
                        value,
                        max: u32::MAX as u64,
                    });
                }
                self.align(4)?;
                self.write_u32(value as u32)
            }
            TransferSyntax::Ndr64 => {
                self.align(8)?;
                self.write_u64(value)
            }
        }
    }

    pub fn read_count(&mut self) -> NdrResult<u64> {
        match self.syntax {
            TransferSyntax::Ndr32 => {
                self.align(4)?;
                self.read_u32().map(u64::from)
            }
            TransferSyntax::Ndr64 => {
                self.align(8)?;
                self.read_u64()
            }
        }
    }

    pub fn read_count_limited(&mut self, max: u64) -> NdrResult<u64> {
        let value = self.read_count()?;
        if value > max {
            return Err(NdrError::InvalidCount { value, max });
        }
        Ok(value)
    }

    pub fn read_default_count(&mut self) -> NdrResult<u64> {
        self.read_count_limited(DEFAULT_MAX_COLLECTION_COUNT)
    }

    pub fn write_pointer_value(&mut self, value: u64) -> NdrResult<()> {
        match self.syntax {
            TransferSyntax::Ndr32 => {
                if value > u32::MAX as u64 {
                    return Err(NdrError::InvalidCount {
                        value,
                        max: u32::MAX as u64,
                    });
                }
                self.align(4)?;
                self.write_u32(value as u32)
            }
            TransferSyntax::Ndr64 => {
                self.align(8)?;
                self.write_u64(value)
            }
        }
    }

    pub fn read_pointer_value(&mut self) -> NdrResult<u64> {
        match self.syntax {
            TransferSyntax::Ndr32 => {
                self.align(4)?;
                self.read_u32().map(u64::from)
            }
            TransferSyntax::Ndr64 => {
                self.align(8)?;
                self.read_u64()
            }
        }
    }

    pub fn align(&mut self, alignment: usize) -> NdrResult<()> {
        if alignment == 0 {
            return Err(NdrError::AlignmentError {
                position: self.position,
                required_alignment: alignment,
            });
        }

        let padding = (alignment - (self.position % alignment)) % alignment;
        if padding == 0 {
            return Ok(());
        }

        if self.write_padding {
            self.write_bytes(&vec![0; padding])
        } else if self.position + padding > self.len() {
            Err(NdrError::BufferUnderflow {
                position: self.position,
                needed: padding,
                available: self.remaining(),
            })
        } else {
            self.position += padding;
            Ok(())
        }
    }

    pub fn write_u8(&mut self, value: u8) -> NdrResult<()> {
        self.ensure_writable(1)?;
        match &mut self.storage {
            CursorStorage::Borrowed(buffer) => buffer[self.position] = value,
            CursorStorage::Owned(buffer) => buffer[self.position] = value,
        }
        self.position += 1;
        Ok(())
    }

    pub fn write_bytes(&mut self, bytes: &[u8]) -> NdrResult<()> {
        self.ensure_writable(bytes.len())?;
        match &mut self.storage {
            CursorStorage::Borrowed(buffer) => {
                buffer[self.position..self.position + bytes.len()].copy_from_slice(bytes)
            }
            CursorStorage::Owned(buffer) => {
                buffer[self.position..self.position + bytes.len()].copy_from_slice(bytes)
            }
        }
        self.position += bytes.len();
        Ok(())
    }

    pub fn write_deferred_placeholder(&mut self) -> NdrResult<usize> {
        let pos = self.position;
        self.write_pointer_value(0x0002_0000)?;
        Ok(pos)
    }

    pub fn write_at_position(&mut self, pos: usize, data: &[u8]) -> NdrResult<()> {
        let end = pos
            .checked_add(data.len())
            .ok_or(NdrError::BufferOverflow {
                position: pos,
                needed: data.len(),
                capacity: self.len(),
            })?;
        if end > self.len() {
            return Err(NdrError::BufferOverflow {
                position: pos,
                needed: data.len(),
                capacity: self.len(),
            });
        }
        match &mut self.storage {
            CursorStorage::Borrowed(buffer) => buffer[pos..end].copy_from_slice(data),
            CursorStorage::Owned(buffer) => buffer[pos..end].copy_from_slice(data),
        }
        Ok(())
    }

    pub fn defer_write(&mut self, data: Vec<u8>) -> usize {
        let pos = self.position;
        self.deferred_queue.push(DeferredWrite { data });
        pos
    }

    pub fn write_null_pointer(&mut self) -> NdrResult<()> {
        self.write_pointer_value(0)
    }

    pub fn write_pointer_id(&mut self, id: u32) -> NdrResult<()> {
        self.write_pointer_value(u64::from(id))
    }

    pub fn write_u16(&mut self, value: u16) -> NdrResult<()> {
        let bytes = match self.drep.byte_order {
            ByteOrder::Little => value.to_le_bytes(),
            ByteOrder::Big => value.to_be_bytes(),
        };
        self.write_bytes(&bytes)
    }

    pub fn write_u32(&mut self, value: u32) -> NdrResult<()> {
        let bytes = match self.drep.byte_order {
            ByteOrder::Little => value.to_le_bytes(),
            ByteOrder::Big => value.to_be_bytes(),
        };
        self.write_bytes(&bytes)
    }

    pub fn write_u64(&mut self, value: u64) -> NdrResult<()> {
        let bytes = match self.drep.byte_order {
            ByteOrder::Little => value.to_le_bytes(),
            ByteOrder::Big => value.to_be_bytes(),
        };
        self.write_bytes(&bytes)
    }

    pub fn write_i16(&mut self, value: i16) -> NdrResult<()> {
        self.write_u16(value as u16)
    }

    pub fn write_i32(&mut self, value: i32) -> NdrResult<()> {
        self.write_u32(value as u32)
    }

    pub fn write_i64(&mut self, value: i64) -> NdrResult<()> {
        self.write_u64(value as u64)
    }

    pub fn write_f32(&mut self, value: f32) -> NdrResult<()> {
        let bytes = match self.drep.byte_order {
            ByteOrder::Little => value.to_bits().to_le_bytes(),
            ByteOrder::Big => value.to_bits().to_be_bytes(),
        };
        self.write_bytes(&bytes)
    }

    pub fn write_f64(&mut self, value: f64) -> NdrResult<()> {
        let bytes = match self.drep.byte_order {
            ByteOrder::Little => value.to_bits().to_le_bytes(),
            ByteOrder::Big => value.to_bits().to_be_bytes(),
        };
        self.write_bytes(&bytes)
    }

    pub fn peek_u32(&self) -> NdrResult<u32> {
        if self.position + 4 > self.len() {
            return Err(NdrError::BufferUnderflow {
                position: self.position,
                needed: 4,
                available: self.remaining(),
            });
        }
        let bytes = match &self.storage {
            CursorStorage::Borrowed(buffer) => &buffer[self.position..self.position + 4],
            CursorStorage::Owned(buffer) => &buffer[self.position..self.position + 4],
        };
        let array = [bytes[0], bytes[1], bytes[2], bytes[3]];
        Ok(match self.drep.byte_order {
            ByteOrder::Little => u32::from_le_bytes(array),
            ByteOrder::Big => u32::from_be_bytes(array),
        })
    }

    pub fn read_pointer_id(&mut self) -> NdrResult<u32> {
        let value = self.read_pointer_value()?;
        u32::try_from(value).map_err(|_| NdrError::InvalidCount {
            value,
            max: u32::MAX as u64,
        })
    }

    pub fn is_null_pointer(&mut self) -> NdrResult<bool> {
        let pos = self.position;
        let result = self.read_pointer_value().map(|value| value == 0);
        self.position = pos;
        result
    }

    pub fn read_u8(&mut self) -> NdrResult<u8> {
        if self.position >= self.len() {
            return Err(NdrError::BufferUnderflow {
                position: self.position,
                needed: 1,
                available: 0,
            });
        }
        let value = match &self.storage {
            CursorStorage::Borrowed(buffer) => buffer[self.position],
            CursorStorage::Owned(buffer) => buffer[self.position],
        };
        self.position += 1;
        Ok(value)
    }

    pub fn read_bytes(&mut self, len: usize) -> NdrResult<&[u8]> {
        if self
            .position
            .checked_add(len)
            .is_none_or(|end| end > self.len())
        {
            return Err(NdrError::BufferUnderflow {
                position: self.position,
                needed: len,
                available: self.remaining(),
            });
        }
        let start = self.position;
        self.position += len;
        Ok(match &self.storage {
            CursorStorage::Borrowed(buffer) => &buffer[start..start + len],
            CursorStorage::Owned(buffer) => &buffer[start..start + len],
        })
    }

    pub fn read_u16(&mut self) -> NdrResult<u16> {
        let bytes = self.read_bytes(2)?;
        let array = [bytes[0], bytes[1]];
        Ok(match self.drep.byte_order {
            ByteOrder::Little => u16::from_le_bytes(array),
            ByteOrder::Big => u16::from_be_bytes(array),
        })
    }

    pub fn read_u32(&mut self) -> NdrResult<u32> {
        let bytes = self.read_bytes(4)?;
        let array = [bytes[0], bytes[1], bytes[2], bytes[3]];
        Ok(match self.drep.byte_order {
            ByteOrder::Little => u32::from_le_bytes(array),
            ByteOrder::Big => u32::from_be_bytes(array),
        })
    }

    pub fn read_u64(&mut self) -> NdrResult<u64> {
        let bytes = self.read_bytes(8)?;
        let array = [
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ];
        Ok(match self.drep.byte_order {
            ByteOrder::Little => u64::from_le_bytes(array),
            ByteOrder::Big => u64::from_be_bytes(array),
        })
    }

    pub fn read_i16(&mut self) -> NdrResult<i16> {
        Ok(self.read_u16()? as i16)
    }

    pub fn read_i32(&mut self) -> NdrResult<i32> {
        Ok(self.read_u32()? as i32)
    }

    pub fn read_i64(&mut self) -> NdrResult<i64> {
        Ok(self.read_u64()? as i64)
    }

    pub fn read_f32(&mut self) -> NdrResult<f32> {
        Ok(f32::from_bits(self.read_u32()?))
    }

    pub fn read_f64(&mut self) -> NdrResult<f64> {
        Ok(f64::from_bits(self.read_u64()?))
    }

    pub fn flush_deferred(&mut self) -> NdrResult<()> {
        while !self.deferred_queue.is_empty() {
            let deferred: Vec<DeferredWrite> = self.deferred_queue.drain(..).collect();
            for dw in deferred {
                self.write_bytes(&dw.data)?;
            }
        }
        Ok(())
    }

    pub fn deferred_queue(&self) -> &[DeferredWrite] {
        &self.deferred_queue
    }

    pub fn clear_deferred(&mut self) {
        self.deferred_queue.clear();
    }
}

pub type NdrWriteCursor = NdrCursor<'static>;
pub type NdrReadCursor = NdrCursor<'static>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drep::DataRepresentation;

    #[test]
    fn writer_grows_without_preallocated_buffer() {
        let mut cursor = NdrCursor::new_writer(DataRepresentation::windows_default());

        cursor.write_u32(0x1234_5678).unwrap();
        cursor.write_u8(0xAA).unwrap();

        assert_eq!(cursor.position(), 5);
        assert_eq!(cursor.into_inner(), vec![0x78, 0x56, 0x34, 0x12, 0xAA]);
    }

    #[test]
    fn borrowed_cursor_keeps_fixed_capacity() {
        let mut buffer = [0u8; 2];
        let mut cursor = NdrCursor::new(&mut buffer, DataRepresentation::windows_default());

        cursor.write_u8(1).unwrap();
        cursor.write_u8(2).unwrap();

        assert!(cursor.write_u8(3).is_err());
    }

    #[test]
    fn read_cursor_does_not_extend_on_alignment() {
        let bytes = [0xAA, 0x00, 0x34, 0x12];
        let mut cursor = NdrCursor::from_bytes(&bytes, DataRepresentation::windows_default());

        assert_eq!(cursor.read_u8().unwrap(), 0xAA);
        cursor.align(2).unwrap();
        assert_eq!(cursor.read_u16().unwrap(), 0x1234);
    }

    #[test]
    fn flush_deferred_appends_referents() {
        let mut cursor = NdrCursor::new_writer(DataRepresentation::windows_default());

        cursor.write_u32(1).unwrap();
        cursor.defer_write(vec![0xAA, 0xBB]);
        cursor.write_u8(2).unwrap();
        cursor.flush_deferred().unwrap();

        assert_eq!(cursor.into_inner(), vec![1, 0, 0, 0, 2, 0xAA, 0xBB]);
    }

    #[test]
    fn ndr64_count_and_pointer_are_64_bit() {
        let mut cursor = NdrCursor::new_writer_with_syntax(
            DataRepresentation::windows_default(),
            TransferSyntax::Ndr64,
        );

        cursor.write_count(3).unwrap();
        cursor.write_pointer_value(0x0002_0000).unwrap();

        assert_eq!(
            cursor.into_inner(),
            vec![3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0]
        );
    }
}
