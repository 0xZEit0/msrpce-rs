//! NDR Pipe Types conforme à [MS-RPCE] section 2.2.2.4

use crate::core::{NdrCursor, NdrDeserialize, NdrSerialize, DEFAULT_MAX_COLLECTION_COUNT};
use crate::error::{NdrError, NdrResult};

/// Sérialiseur de pipe
pub struct PipeWriter<T> {
    buffer: Vec<T>,
    is_done: bool,
}

impl<T> PipeWriter<T> {
    pub fn new(chunk_size: usize) -> Self {
        Self {
            buffer: Vec::with_capacity(chunk_size),
            is_done: false,
        }
    }

    pub fn add(&mut self, item: T) {
        if !self.is_done {
            self.buffer.push(item);
        }
    }

    pub fn add_all(&mut self, items: impl IntoIterator<Item = T>) {
        for item in items {
            self.add(item);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.buffer.is_empty()
    }

    pub fn len(&self) -> usize {
        self.buffer.len()
    }

    pub fn flush(&mut self, cursor: &mut NdrCursor) -> NdrResult<()>
    where
        T: NdrSerialize,
    {
        if cursor.is_ndr64() {
            return Err("NDR64 pipes are not supported yet".into());
        }
        if self.buffer.is_empty() {
            return Ok(());
        }

        let to_send = std::mem::take(&mut self.buffer);
        (to_send.len() as u32).serialize(cursor)?;
        for item in to_send {
            item.serialize(cursor)?;
        }
        Ok(())
    }

    pub fn finish(&mut self, cursor: &mut NdrCursor) -> NdrResult<()>
    where
        T: NdrSerialize,
    {
        if cursor.is_ndr64() {
            return Err("NDR64 pipes are not supported yet".into());
        }
        if !self.is_done {
            self.flush(cursor)?;
            0u32.serialize(cursor)?;
            self.is_done = true;
        }
        Ok(())
    }
}

/// Désérialiseur de pipe
pub struct PipeReader<T> {
    current_chunk: Vec<T>,
    current_index: usize,
    is_done: bool,
}

impl<T> PipeReader<T> {
    pub fn new() -> Self {
        Self {
            current_chunk: Vec::new(),
            current_index: 0,
            is_done: false,
        }
    }

    pub fn next(&mut self, cursor: &mut NdrCursor) -> NdrResult<Option<T>>
    where
        T: NdrDeserialize,
    {
        if cursor.is_ndr64() {
            return Err("NDR64 pipes are not supported yet".into());
        }
        if self.is_done {
            return Ok(None);
        }

        // Si on a des éléments dans le chunk courant, les retourner
        if self.current_index < self.current_chunk.len() {
            let item = self.current_chunk.remove(self.current_index);
            return Ok(Some(item));
        }

        // Sinon, lire le prochain chunk
        let count = u32::deserialize(cursor)?;
        validate_pipe_count(count)?;

        if count == 0 {
            self.is_done = true;
            return Ok(None);
        }

        // Lire le nouveau chunk
        let mut new_chunk = Vec::with_capacity(count as usize);
        for _ in 0..count {
            new_chunk.push(T::deserialize(cursor)?);
        }

        self.current_chunk = new_chunk;
        self.current_index = 0;

        if self.current_chunk.is_empty() {
            self.is_done = true;
            Ok(None)
        } else {
            let item = self.current_chunk.remove(0);
            Ok(Some(item))
        }
    }

    pub fn collect_all(&mut self, cursor: &mut NdrCursor) -> NdrResult<Vec<T>>
    where
        T: NdrDeserialize,
    {
        let mut result = Vec::new();
        while let Some(item) = self.next(cursor)? {
            result.push(item);
        }
        Ok(result)
    }

    pub fn is_done(&self) -> bool {
        self.is_done && self.current_index >= self.current_chunk.len()
    }

    pub fn reset(&mut self) {
        self.current_chunk.clear();
        self.current_index = 0;
        self.is_done = false;
    }
}

impl<T> Default for PipeReader<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// Type pipe complet
pub struct Pipe<T> {
    items: Vec<T>,
    position: usize,
    chunk_size: usize,
}

impl<T> Pipe<T> {
    pub fn new(chunk_size: usize) -> Self {
        Self {
            items: Vec::new(),
            position: 0,
            chunk_size,
        }
    }

    pub fn with_items(items: Vec<T>, chunk_size: usize) -> Self {
        Self {
            items,
            position: 0,
            chunk_size,
        }
    }

    pub fn push(&mut self, item: T) {
        self.items.push(item);
    }

    pub fn extend(&mut self, items: impl IntoIterator<Item = T>) {
        self.items.extend(items);
    }

    pub fn is_empty(&self) -> bool {
        self.position >= self.items.len()
    }

    pub fn remaining(&self) -> usize {
        self.items.len().saturating_sub(self.position)
    }

    pub fn serialize_all(&mut self, cursor: &mut NdrCursor) -> NdrResult<()>
    where
        T: NdrSerialize,
    {
        if cursor.is_ndr64() {
            return Err("NDR64 pipes are not supported yet".into());
        }
        while self.position < self.items.len() {
            let end = std::cmp::min(self.position + self.chunk_size, self.items.len());
            let chunk = &self.items[self.position..end];
            self.position = end;

            (chunk.len() as u32).serialize(cursor)?;
            for item in chunk {
                item.serialize(cursor)?;
            }
        }
        0u32.serialize(cursor)?;
        Ok(())
    }
}

/// Fonction utilitaire pour sérialiser un itérateur en pipe
pub fn serialize_pipe<T, I>(cursor: &mut NdrCursor, items: I, chunk_size: usize) -> NdrResult<()>
where
    T: NdrSerialize,
    I: IntoIterator<Item = T>,
{
    if cursor.is_ndr64() {
        return Err("NDR64 pipes are not supported yet".into());
    }
    let mut chunk = Vec::with_capacity(chunk_size);
    for item in items {
        chunk.push(item);
        if chunk.len() >= chunk_size {
            (chunk.len() as u32).serialize(cursor)?;
            for item in chunk.drain(..) {
                item.serialize(cursor)?;
            }
        }
    }

    if !chunk.is_empty() {
        (chunk.len() as u32).serialize(cursor)?;
        for item in chunk {
            item.serialize(cursor)?;
        }
    }

    0u32.serialize(cursor)?;
    Ok(())
}

/// Fonction utilitaire pour désérialiser un pipe complet
pub fn deserialize_pipe<T>(cursor: &mut NdrCursor) -> NdrResult<Vec<T>>
where
    T: NdrDeserialize,
{
    if cursor.is_ndr64() {
        return Err("NDR64 pipes are not supported yet".into());
    }
    let mut result = Vec::new();
    loop {
        let count = u32::deserialize(cursor)?;
        validate_pipe_count(count)?;
        if count == 0 {
            break;
        }
        for _ in 0..count {
            result.push(T::deserialize(cursor)?);
        }
    }
    Ok(result)
}

/// Désérialiseur paresseux de pipe (génère un itérateur)
pub struct PipeIterator<'a, T> {
    cursor: &'a mut NdrCursor<'a>,
    current_chunk: Vec<T>,
    current_index: usize,
}

impl<'a, T> PipeIterator<'a, T> {
    pub fn new(cursor: &'a mut NdrCursor<'a>) -> Self {
        Self {
            cursor,
            current_chunk: Vec::new(),
            current_index: 0,
        }
    }
}

impl<'a, T: NdrDeserialize> Iterator for PipeIterator<'a, T> {
    type Item = NdrResult<T>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.cursor.is_ndr64() {
            return Some(Err("NDR64 pipes are not supported yet".into()));
        }
        // D'abord, vérifier le chunk courant
        if self.current_index < self.current_chunk.len() {
            let item = self.current_chunk.remove(self.current_index);
            return Some(Ok(item));
        }

        // Lire le prochain chunk
        let count = match u32::deserialize(self.cursor) {
            Ok(c) => c,
            Err(e) => return Some(Err(e)),
        };
        if let Err(e) = validate_pipe_count(count) {
            return Some(Err(e));
        }

        if count == 0 {
            return None;
        }

        let mut new_chunk = Vec::with_capacity(count as usize);
        for _ in 0..count {
            match T::deserialize(self.cursor) {
                Ok(item) => new_chunk.push(item),
                Err(e) => return Some(Err(e)),
            }
        }

        self.current_chunk = new_chunk;
        self.current_index = 0;

        if self.current_chunk.is_empty() {
            None
        } else {
            let item = self.current_chunk.remove(0);
            Some(Ok(item))
        }
    }
}

fn validate_pipe_count(count: u32) -> NdrResult<()> {
    let value = u64::from(count);
    if value > DEFAULT_MAX_COLLECTION_COUNT {
        return Err(NdrError::InvalidCount {
            value,
            max: DEFAULT_MAX_COLLECTION_COUNT,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::NdrCursor;
    use crate::drep::{DataRepresentation, TransferSyntax};

    fn create_cursor(buf: &mut [u8]) -> NdrCursor<'_> {
        NdrCursor::new(buf, DataRepresentation::windows_default())
    }

    #[test]
    fn test_pipe_serialize_simple() {
        let mut buf = [0u8; 1024];
        let mut cursor = create_cursor(&mut buf);

        let items = vec![1u32, 2, 3, 4, 5];
        serialize_pipe(&mut cursor, items, 2).unwrap();

        cursor.reset_position();

        let deserialized = deserialize_pipe::<u32>(&mut cursor).unwrap();
        assert_eq!(deserialized, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_pipe_empty() {
        let mut buf = [0u8; 1024];
        let mut cursor = create_cursor(&mut buf);

        let items: Vec<u32> = vec![];
        serialize_pipe(&mut cursor, items, 2).unwrap();

        cursor.reset_position();
        let deserialized = deserialize_pipe::<u32>(&mut cursor).unwrap();
        assert!(deserialized.is_empty());
    }

    #[test]
    fn test_pipe_writer() {
        let mut buf = [0u8; 1024];
        let mut cursor = create_cursor(&mut buf);

        let mut pipe = PipeWriter::new(3);
        pipe.add(1u32);
        pipe.add(2);
        pipe.add(3);
        pipe.flush(&mut cursor).unwrap();
        pipe.add(4);
        pipe.add(5);
        pipe.flush(&mut cursor).unwrap();
        pipe.finish(&mut cursor).unwrap();

        cursor.reset_position();

        let deserialized = deserialize_pipe::<u32>(&mut cursor).unwrap();
        assert_eq!(deserialized, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_pipe_reader() {
        let mut buf = [0u8; 1024];
        let mut cursor = create_cursor(&mut buf);

        let items = vec![1u32, 2, 3, 4, 5, 6, 7];
        serialize_pipe(&mut cursor, items, 3).unwrap();

        cursor.reset_position();

        let mut reader: PipeReader<u32> = PipeReader::new();
        let mut result = Vec::new();
        while let Some(item) = reader.next(&mut cursor).unwrap() {
            result.push(item);
        }
        assert_eq!(result, vec![1, 2, 3, 4, 5, 6, 7]);
    }

    #[test]
    fn test_pipe_collect_all() {
        let mut buf = [0u8; 1024];
        let mut cursor = create_cursor(&mut buf);

        let items = vec![1u32, 2, 3, 4, 5];
        serialize_pipe(&mut cursor, items, 2).unwrap();

        cursor.reset_position();

        let mut reader: PipeReader<u32> = PipeReader::new();
        let result = reader.collect_all(&mut cursor).unwrap();
        assert_eq!(result, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_pipe_iterator() {
        let mut buf = [0u8; 1024];
        let mut cursor = create_cursor(&mut buf);

        let items = vec![1u32, 2, 3, 4, 5];
        serialize_pipe(&mut cursor, items, 2).unwrap();

        cursor.reset_position();

        let iterator = PipeIterator::<u32>::new(&mut cursor);
        let result: NdrResult<Vec<u32>> = iterator.collect();
        assert_eq!(result.unwrap(), vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_pipe_large_data() {
        let mut buf = [0u8; 4096];
        let mut cursor = create_cursor(&mut buf);

        let items: Vec<u32> = (0..100).collect();
        serialize_pipe(&mut cursor, items.clone(), 10).unwrap();

        cursor.reset_position();

        let deserialized = deserialize_pipe::<u32>(&mut cursor).unwrap();
        assert_eq!(deserialized, items);
    }

    #[test]
    fn test_pipe_with_strings() {
        let mut buf = [0u8; 1024];
        let mut cursor = create_cursor(&mut buf);

        let items = vec![
            "Hello".to_string(),
            "World".to_string(),
            "Pipe".to_string(),
            "Test".to_string(),
        ];
        serialize_pipe(&mut cursor, items.clone(), 2).unwrap();

        cursor.reset_position();

        let deserialized = deserialize_pipe::<String>(&mut cursor).unwrap();
        assert_eq!(deserialized, vec!["Hello", "World", "Pipe", "Test"]);
    }

    #[test]
    fn test_pipe_state() {
        let mut pipe = Pipe::<u32>::new(3);
        pipe.push(1);
        pipe.push(2);
        pipe.push(3);
        pipe.push(4);

        let mut buf = [0u8; 1024];
        let mut cursor = create_cursor(&mut buf);
        pipe.serialize_all(&mut cursor).unwrap();

        cursor.reset_position();

        let deserialized = deserialize_pipe::<u32>(&mut cursor).unwrap();
        assert_eq!(deserialized, vec![1, 2, 3, 4]);
    }

    #[test]
    fn test_ndr64_pipe_is_unsupported() {
        let mut cursor = NdrCursor::new_writer_with_syntax(
            DataRepresentation::windows_default(),
            TransferSyntax::Ndr64,
        );

        let result = serialize_pipe::<u32, _>(&mut cursor, vec![1u32, 2], 2);

        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("NDR64 pipes"));
    }
}
