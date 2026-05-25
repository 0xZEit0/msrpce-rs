//! NDR Array Types
//!
//! According to the NDR specification, arrays can be:
//! - Fixed: known size at compile time
//! - Conformant: maximum size sent as a u32 prefix
//! - Varying: offset and actual count sent as u32 prefixes
//! - Conformant-varying: both max size and offset/actual count

use crate::core::{NdrCursor, NdrDeserialize, NdrSerialize};
use crate::error::NdrResult;

impl<T: NdrSerialize> NdrSerialize for Vec<T> {
    fn serialize(&self, cursor: &mut NdrCursor) -> NdrResult<()> {
        cursor.write_count(self.len() as u64)?;
        for element in self {
            element.serialize(cursor)?;
        }
        Ok(())
    }
}

impl<T: NdrDeserialize> NdrDeserialize for Vec<T> {
    fn deserialize(cursor: &mut NdrCursor) -> NdrResult<Self> {
        let count = cursor.read_default_count()?;
        let capacity = usize::try_from(count)
            .map_err(|_| format!("Array count {} exceeds usize::MAX", count))?;
        let mut elements = Vec::with_capacity(capacity);
        for _ in 0..count {
            elements.push(T::deserialize(cursor)?);
        }
        Ok(elements)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NdrConformantArray<T> {
    pub max_count: u64,
    pub elements: Vec<T>,
}

impl<T> NdrConformantArray<T> {
    pub fn new(elements: Vec<T>) -> Self {
        Self {
            max_count: elements.len() as u64,
            elements,
        }
    }

    pub fn with_max_count(max_count: u64, elements: Vec<T>) -> NdrResult<Self> {
        if elements.len() as u64 != max_count {
            return Err(format!(
                "Conformant array max_count {} does not match element count {}",
                max_count,
                elements.len()
            )
            .into());
        }
        Ok(Self {
            max_count,
            elements,
        })
    }
}

impl<T: NdrSerialize> NdrSerialize for NdrConformantArray<T> {
    fn serialize(&self, cursor: &mut NdrCursor) -> NdrResult<()> {
        if self.elements.len() as u64 != self.max_count {
            return Err(format!(
                "Conformant array max_count {} does not match element count {}",
                self.max_count,
                self.elements.len()
            )
            .into());
        }
        serialize_conformant(cursor, self.max_count, &self.elements, |elem, c| {
            elem.serialize(c)
        })
    }
}

impl<T: NdrDeserialize> NdrDeserialize for NdrConformantArray<T> {
    fn deserialize(cursor: &mut NdrCursor) -> NdrResult<Self> {
        let max_count = cursor.read_default_count()?;
        let capacity = usize::try_from(max_count)
            .map_err(|_| format!("Conformant array count {} exceeds usize::MAX", max_count))?;
        let mut elements = Vec::with_capacity(capacity);
        for _ in 0..max_count {
            elements.push(T::deserialize(cursor)?);
        }
        Ok(Self {
            max_count,
            elements,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NdrVaryingArray<T> {
    pub offset: u64,
    pub actual_count: u64,
    pub elements: Vec<T>,
}

impl<T> NdrVaryingArray<T> {
    pub fn new(elements: Vec<T>) -> Self {
        Self {
            offset: 0,
            actual_count: elements.len() as u64,
            elements,
        }
    }

    pub fn with_bounds(offset: u64, actual_count: u64, elements: Vec<T>) -> NdrResult<Self> {
        if elements.len() as u64 != actual_count {
            return Err(format!(
                "Varying array actual_count {} does not match element count {}",
                actual_count,
                elements.len()
            )
            .into());
        }
        Ok(Self {
            offset,
            actual_count,
            elements,
        })
    }
}

impl<T: NdrSerialize> NdrSerialize for NdrVaryingArray<T> {
    fn serialize(&self, cursor: &mut NdrCursor) -> NdrResult<()> {
        if self.elements.len() as u64 != self.actual_count {
            return Err(format!(
                "Varying array actual_count {} does not match element count {}",
                self.actual_count,
                self.elements.len()
            )
            .into());
        }
        serialize_varying(
            cursor,
            self.offset,
            self.actual_count,
            &self.elements,
            |elem, c| elem.serialize(c),
        )
    }
}

impl<T: NdrDeserialize> NdrDeserialize for NdrVaryingArray<T> {
    fn deserialize(cursor: &mut NdrCursor) -> NdrResult<Self> {
        let offset = cursor.read_default_count()?;
        let actual_count = cursor.read_default_count()?;
        let capacity = usize::try_from(actual_count)
            .map_err(|_| format!("Varying array count {} exceeds usize::MAX", actual_count))?;
        let mut elements = Vec::with_capacity(capacity);
        for _ in 0..actual_count {
            elements.push(T::deserialize(cursor)?);
        }
        Ok(Self {
            offset,
            actual_count,
            elements,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NdrConformantVaryingArray<T> {
    pub max_count: u64,
    pub offset: u64,
    pub actual_count: u64,
    pub elements: Vec<T>,
}

impl<T> NdrConformantVaryingArray<T> {
    pub fn new(elements: Vec<T>) -> Self {
        let count = elements.len() as u64;
        Self {
            max_count: count,
            offset: 0,
            actual_count: count,
            elements,
        }
    }

    pub fn with_bounds(
        max_count: u64,
        offset: u64,
        actual_count: u64,
        elements: Vec<T>,
    ) -> NdrResult<Self> {
        if actual_count > max_count {
            return Err(format!(
                "Conformant varying array actual_count {} exceeds max_count {}",
                actual_count, max_count
            )
            .into());
        }
        if offset.saturating_add(actual_count) > max_count {
            return Err(format!(
                "Conformant varying array offset {} + actual_count {} exceeds max_count {}",
                offset, actual_count, max_count
            )
            .into());
        }
        if elements.len() as u64 != actual_count {
            return Err(format!(
                "Conformant varying array actual_count {} does not match element count {}",
                actual_count,
                elements.len()
            )
            .into());
        }
        Ok(Self {
            max_count,
            offset,
            actual_count,
            elements,
        })
    }
}

impl<T: NdrSerialize> NdrSerialize for NdrConformantVaryingArray<T> {
    fn serialize(&self, cursor: &mut NdrCursor) -> NdrResult<()> {
        if self.actual_count > self.max_count
            || self.offset.saturating_add(self.actual_count) > self.max_count
            || self.elements.len() as u64 != self.actual_count
        {
            return Err("Invalid conformant varying array bounds".into());
        }
        serialize_conformant_varying(
            cursor,
            self.max_count,
            self.offset,
            self.actual_count,
            &self.elements,
            |elem, c| elem.serialize(c),
        )
    }
}

impl<T: NdrDeserialize> NdrDeserialize for NdrConformantVaryingArray<T> {
    fn deserialize(cursor: &mut NdrCursor) -> NdrResult<Self> {
        let max_count = cursor.read_default_count()?;
        let offset = cursor.read_default_count()?;
        let actual_count = cursor.read_default_count()?;
        if actual_count > max_count || offset.saturating_add(actual_count) > max_count {
            return Err("Invalid conformant varying array bounds".into());
        }
        let capacity = usize::try_from(actual_count).map_err(|_| {
            format!(
                "Conformant varying array count {} exceeds usize::MAX",
                actual_count
            )
        })?;
        let mut elements = Vec::with_capacity(capacity);
        for _ in 0..actual_count {
            elements.push(T::deserialize(cursor)?);
        }
        Ok(Self {
            max_count,
            offset,
            actual_count,
            elements,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NdrFixedArray<T, const N: usize>(pub [T; N]);

impl<T: NdrSerialize, const N: usize> NdrSerialize for NdrFixedArray<T, N> {
    fn serialize(&self, cursor: &mut NdrCursor) -> NdrResult<()> {
        for element in &self.0 {
            element.serialize(cursor)?;
        }
        Ok(())
    }
}

impl<T: NdrDeserialize, const N: usize> NdrDeserialize for NdrFixedArray<T, N> {
    fn deserialize(cursor: &mut NdrCursor) -> NdrResult<Self> {
        let mut elements = Vec::with_capacity(N);
        for _ in 0..N {
            elements.push(T::deserialize(cursor)?);
        }
        let array: [T; N] = elements
            .try_into()
            .map_err(|_| "Invalid fixed array length".to_string())?;
        Ok(Self(array))
    }
}

// ========== Fixed Arrays (already implemented via [T; N]) ==========
// Les tableaux de taille fixe [T; N] sont déjà implémentés via les primitives
// car NdrSerialize est implémenté pour tout T qui implémente NdrSerialize.

// ========== Conformant Array (max count + elements) ==========

/// Serializes a conformant array (max count + elements)
///
/// # NDR Format
/// - First: max count (u32) - the maximum number of elements
/// - Then: the elements themselves
///
/// # Note
/// This is a helper for cases where you need explicit conformant array semantics.
/// For most cases, using `Vec<T>` with a separate max count field is clearer.
pub fn serialize_conformant<T, F>(
    cursor: &mut NdrCursor,
    max_count: u64,
    elements: &[T],
    mut serialize_element: F,
) -> NdrResult<()>
where
    F: FnMut(&T, &mut NdrCursor) -> NdrResult<()>,
{
    // Serialize the max count
    cursor.write_count(max_count)?;

    // Serialize each element
    for elem in elements {
        serialize_element(elem, cursor)?;
    }

    Ok(())
}

/// Deserializes a conformant array
pub fn deserialize_conformant<T, F>(
    cursor: &mut NdrCursor,
    mut deserialize_element: F,
) -> NdrResult<Vec<T>>
where
    F: FnMut(&mut NdrCursor) -> NdrResult<T>,
{
    // Read the max count
    let max_count = cursor.read_default_count()?;

    // Read max_count elements
    let capacity = usize::try_from(max_count)
        .map_err(|_| format!("Conformant array count {} exceeds usize::MAX", max_count))?;
    let mut result = Vec::with_capacity(capacity);
    for _ in 0..max_count {
        result.push(deserialize_element(cursor)?);
    }

    Ok(result)
}

// ========== Varying Array (offset + actual count + elements) ==========

/// Serializes a varying array (offset + actual count + elements)
///
/// # NDR Format
/// - First: offset (u32) - index of first transmitted element
/// - Then: actual count (u32) - number of elements transmitted
/// - Then: the elements themselves
pub fn serialize_varying<T, F>(
    cursor: &mut NdrCursor,
    offset: u64,
    actual_count: u64,
    elements: &[T],
    mut serialize_element: F,
) -> NdrResult<()>
where
    F: FnMut(&T, &mut NdrCursor) -> NdrResult<()>,
{
    // Serialize offset and actual count
    cursor.write_count(offset)?;
    cursor.write_count(actual_count)?;

    // Serialize the elements (should be exactly actual_count elements)
    for elem in elements {
        serialize_element(elem, cursor)?;
    }

    Ok(())
}

/// Deserializes a varying array
pub fn deserialize_varying<T, F>(
    cursor: &mut NdrCursor,
    mut deserialize_element: F,
) -> NdrResult<Vec<T>>
where
    F: FnMut(&mut NdrCursor) -> NdrResult<T>,
{
    // Read offset and actual count
    let _offset = cursor.read_default_count()?;
    let actual_count = cursor.read_default_count()?;

    // Read actual_count elements
    let capacity = usize::try_from(actual_count)
        .map_err(|_| format!("Varying array count {} exceeds usize::MAX", actual_count))?;
    let mut result = Vec::with_capacity(capacity);
    for _ in 0..actual_count {
        result.push(deserialize_element(cursor)?);
    }

    Ok(result)
}

// ========== Conformant-Varying Array (max + offset + actual + elements) ==========

/// Serializes a conformant-varying array
///
/// # NDR Format
/// - First: max count (u32)
/// - Then: offset (u32)
/// - Then: actual count (u32)
/// - Then: the elements themselves
pub fn serialize_conformant_varying<T, F>(
    cursor: &mut NdrCursor,
    max_count: u64,
    offset: u64,
    actual_count: u64,
    elements: &[T],
    mut serialize_element: F,
) -> NdrResult<()>
where
    F: FnMut(&T, &mut NdrCursor) -> NdrResult<()>,
{
    cursor.write_count(max_count)?;
    cursor.write_count(offset)?;
    cursor.write_count(actual_count)?;

    for elem in elements {
        serialize_element(elem, cursor)?;
    }

    Ok(())
}

/// Deserializes a conformant-varying array
pub fn deserialize_conformant_varying<T, F>(
    cursor: &mut NdrCursor,
    mut deserialize_element: F,
) -> NdrResult<Vec<T>>
where
    F: FnMut(&mut NdrCursor) -> NdrResult<T>,
{
    let _max_count = cursor.read_default_count()?;
    let _offset = cursor.read_default_count()?;
    let actual_count = cursor.read_default_count()?;

    let capacity = usize::try_from(actual_count).map_err(|_| {
        format!(
            "Conformant varying array count {} exceeds usize::MAX",
            actual_count
        )
    })?;
    let mut result = Vec::with_capacity(capacity);
    for _ in 0..actual_count {
        result.push(deserialize_element(cursor)?);
    }

    Ok(result)
}

// ========== Helper trait for arrays ==========

/// Extension trait for `Vec<T>` to serialize as conformant array
///
/// Note: This requires the max count to be provided separately
/// since it's part of the NDR format.
pub trait ConformantArrayExt<T> {
    fn serialize_conformant(&self, cursor: &mut NdrCursor, max_count: u64) -> NdrResult<()>
    where
        T: NdrSerialize;

    fn deserialize_conformant(cursor: &mut NdrCursor) -> NdrResult<Vec<T>>
    where
        T: NdrDeserialize;
}

impl<T> ConformantArrayExt<T> for Vec<T> {
    fn serialize_conformant(&self, cursor: &mut NdrCursor, max_count: u64) -> NdrResult<()>
    where
        T: NdrSerialize,
    {
        serialize_conformant(cursor, max_count, self, |elem, c| elem.serialize(c))
    }

    fn deserialize_conformant(cursor: &mut NdrCursor) -> NdrResult<Vec<T>>
    where
        T: NdrDeserialize,
    {
        deserialize_conformant(cursor, |c| T::deserialize(c))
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
    fn test_fixed_array_via_vec() {
        let mut buffer = [0u8; 12]; // 3 u32 × 4 octets = 12
        let mut cursor = create_cursor(&mut buffer);

        let original = vec![1u32, 2u32, 3u32];

        // For fixed array without metadata, just serialize elements
        for elem in &original {
            elem.serialize(&mut cursor).unwrap();
        }

        cursor.reset_position();

        let mut deserialized = Vec::new();
        for _ in 0..3 {
            deserialized.push(u32::deserialize(&mut cursor).unwrap());
        }

        assert_eq!(original, deserialized);
    }

    #[test]
    fn test_conformant_array() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_cursor(&mut buffer);

        let max_count = 10u64;
        // Un conformant array envoie TOUS les éléments (max_count d'entre eux)
        let elements = vec![1u32, 2u32, 3u32, 4u32, 5u32, 6u32, 7u32, 8u32, 9u32, 10u32];

        serialize_conformant(&mut cursor, max_count, &elements, |e, c| e.serialize(c)).unwrap();

        cursor.reset_position();

        let deserialized = deserialize_conformant(&mut cursor, u32::deserialize).unwrap();

        assert_eq!(elements, deserialized);
    }

    #[test]
    fn test_varying_array() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_cursor(&mut buffer);

        let offset = 5u64;
        let actual_count = 3u64;
        let elements = vec![100u32, 200u32, 300u32];

        serialize_varying(&mut cursor, offset, actual_count, &elements, |e, c| {
            e.serialize(c)
        })
        .unwrap();

        cursor.reset_position();

        let deserialized = deserialize_varying(&mut cursor, u32::deserialize).unwrap();

        assert_eq!(elements, deserialized);
    }

    #[test]
    fn test_conformant_varying_array() {
        let mut buffer = [0u8; 1024];
        let mut cursor = create_cursor(&mut buffer);

        let max_count = 10u64;
        let offset = 2u64;
        let actual_count = 3u64;
        let elements = vec![10u32, 20u32, 30u32];

        serialize_conformant_varying(
            &mut cursor,
            max_count,
            offset,
            actual_count,
            &elements,
            |e, c| e.serialize(c),
        )
        .unwrap();

        cursor.reset_position();

        let deserialized = deserialize_conformant_varying(&mut cursor, u32::deserialize).unwrap();

        assert_eq!(elements, deserialized);
    }

    #[test]
    fn test_empty_conformant_array() {
        let mut buffer = [0u8; 4];
        let mut cursor = create_cursor(&mut buffer);

        let elements: Vec<u32> = vec![];

        serialize_conformant(&mut cursor, 0, &elements, |e, c| e.serialize(c)).unwrap();

        cursor.reset_position();

        let deserialized = deserialize_conformant(&mut cursor, u32::deserialize).unwrap();

        assert!(deserialized.is_empty());
    }

    #[test]
    fn test_ndr64_conformant_varying_array_wire_format() {
        let original = NdrConformantVaryingArray::new(vec![1u16, 2u16]);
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
                1, 0, 2, 0,
            ]
        );
    }
}
