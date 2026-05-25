//! NDR Pointer Types conforme à [MS-RPCE] section 2.2.2.2
//!
//! Support complet pour:
//! - Reference pointers (jamais NULL)
//! - Unique pointers (peuvent être NULL, pas d'alias)
//! - Full pointers (peuvent être NULL, support des alias)
//! - Deferral des référents pour les pointeurs imbriqués

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::core::{NdrCursor, NdrDeserialize, NdrSerialize};
use crate::error::NdrResult;

pub type ReferentId = u32;

// ========== BOX SUPPORT ==========

impl<T: NdrSerialize> NdrSerialize for Box<T> {
    fn serialize(&self, cursor: &mut NdrCursor) -> NdrResult<()> {
        self.as_ref().serialize(cursor)
    }
}

impl<T: NdrDeserialize> NdrDeserialize for Box<T> {
    fn deserialize(cursor: &mut NdrCursor) -> NdrResult<Self> {
        Ok(Box::new(T::deserialize(cursor)?))
    }
}

// ========== CONSTANTS ==========

const POINTER_NULL: u32 = 0x00000000;
const DEFAULT_REFERENT_ID: u32 = 0x0002_0000;

// ========== REFERENCE POINTER (MS-RPCE 2.2.2.2.1) ==========
// Jamais NULL, pas d'ID, le référent est inline

#[derive(Debug, PartialEq, Clone)]
pub struct RefPtr<T>(pub T);

impl<T> RefPtr<T> {
    pub fn new(value: T) -> Self {
        Self(value)
    }

    pub fn into_inner(self) -> T {
        self.0
    }

    pub fn inner(&self) -> &T {
        &self.0
    }
}

impl<T: NdrSerialize> NdrSerialize for RefPtr<T> {
    fn serialize(&self, cursor: &mut NdrCursor) -> NdrResult<()> {
        // Reference pointer: le référent est sérialisé inline
        self.0.serialize(cursor)
    }
}

impl<T: NdrDeserialize> NdrDeserialize for RefPtr<T> {
    fn deserialize(cursor: &mut NdrCursor) -> NdrResult<Self> {
        T::deserialize(cursor).map(RefPtr)
    }
}

// ========== UNIQUE POINTER (MS-RPCE 2.2.2.2.2) ==========
// Peut être NULL, pas d'alias

#[derive(Debug, PartialEq, Clone)]
pub enum UniquePtr<T> {
    Some(T),
    None,
}

impl<T> UniquePtr<T> {
    pub fn some(value: T) -> Self {
        Self::Some(value)
    }

    pub fn none() -> Self {
        Self::None
    }

    pub fn is_some(&self) -> bool {
        matches!(self, Self::Some(_))
    }

    pub fn is_none(&self) -> bool {
        matches!(self, Self::None)
    }

    pub fn as_ref(&self) -> Option<&T> {
        match self {
            Self::Some(v) => Some(v),
            Self::None => None,
        }
    }
}

impl<T: NdrSerialize> NdrSerialize for UniquePtr<T> {
    fn serialize(&self, cursor: &mut NdrCursor) -> NdrResult<()> {
        match self {
            UniquePtr::Some(val) => {
                // Non-NULL: écrire ID (1) + valeur
                cursor.write_pointer_value(1)?;
                val.serialize(cursor)
            }
            UniquePtr::None => cursor.write_null_pointer(),
        }
    }
}

impl<T: NdrDeserialize> NdrDeserialize for UniquePtr<T> {
    fn deserialize(cursor: &mut NdrCursor) -> NdrResult<Self> {
        let id = cursor.read_pointer_value()?;
        if id == u64::from(POINTER_NULL) {
            Ok(UniquePtr::None)
        } else {
            Ok(UniquePtr::Some(T::deserialize(cursor)?))
        }
    }
}

// ========== FULL POINTER (MS-RPCE 2.2.2.2.3) ==========
// Support des alias avec système de referent_id

#[derive(Debug, PartialEq, Clone)]
pub enum FullPtr<T> {
    Some(T),
    None,
}

impl<T> FullPtr<T> {
    pub fn some(value: T) -> Self {
        Self::Some(value)
    }

    pub fn none() -> Self {
        Self::None
    }
}

// Version simple sans contexte (pour top-level)
impl<T: NdrSerialize> NdrSerialize for FullPtr<T> {
    fn serialize(&self, cursor: &mut NdrCursor) -> NdrResult<()> {
        match self {
            FullPtr::Some(val) => {
                cursor.write_pointer_value(1)?;
                val.serialize(cursor)
            }
            FullPtr::None => cursor.write_null_pointer(),
        }
    }
}

impl<T: NdrDeserialize> NdrDeserialize for FullPtr<T> {
    fn deserialize(cursor: &mut NdrCursor) -> NdrResult<Self> {
        let id = cursor.read_pointer_value()?;
        if id == u64::from(POINTER_NULL) {
            Ok(FullPtr::None)
        } else {
            Ok(FullPtr::Some(T::deserialize(cursor)?))
        }
    }
}

// ========== FULL POINTER AVEC CONTEXTE (support des alias) ==========

/// Contexte pour la sérialisation des full pointers
#[derive(Debug, Clone)]
pub struct SerializePtrContext {
    referent_map: Rc<RefCell<HashMap<*const (), ReferentId>>>,
    next_id: Rc<RefCell<ReferentId>>,
}

impl SerializePtrContext {
    pub fn new() -> Self {
        Self {
            referent_map: Rc::new(RefCell::new(HashMap::new())),
            next_id: Rc::new(RefCell::new(1)),
        }
    }

    pub fn register_or_get(&mut self, ptr_addr: *const ()) -> ReferentId {
        let mut map = self.referent_map.borrow_mut();
        if let Some(&id) = map.get(&ptr_addr) {
            id
        } else {
            let id = *self.next_id.borrow();
            *self.next_id.borrow_mut() += 1;
            map.insert(ptr_addr, id);
            id
        }
    }

    pub fn is_registered(&self, ptr_addr: *const ()) -> bool {
        self.referent_map.borrow().contains_key(&ptr_addr)
    }

    pub fn reset(&mut self) {
        self.referent_map.borrow_mut().clear();
        *self.next_id.borrow_mut() = 1;
    }
}

impl Default for SerializePtrContext {
    fn default() -> Self {
        Self::new()
    }
}

/// Contexte pour la désérialisation des full pointers
#[derive(Debug, Default, Clone)]
pub struct DeserializePtrContext {
    referent_store: Rc<RefCell<HashMap<ReferentId, Vec<u8>>>>,
}

impl DeserializePtrContext {
    pub fn new() -> Self {
        Self {
            referent_store: Rc::new(RefCell::new(HashMap::new())),
        }
    }

    pub fn store_referent(&mut self, id: ReferentId, data: Vec<u8>) {
        self.referent_store.borrow_mut().insert(id, data);
    }

    pub fn get_referent(&self, id: ReferentId) -> Option<Vec<u8>> {
        self.referent_store.borrow().get(&id).cloned()
    }

    pub fn reset(&mut self) {
        self.referent_store.borrow_mut().clear();
    }
}

/// Full pointer avec support de contexte (pour les alias et deferral)
pub struct FullPtrContext<T> {
    pub value: Option<T>,
}

impl<T> FullPtrContext<T> {
    pub fn some(value: T) -> Self {
        Self { value: Some(value) }
    }

    pub fn none() -> Self {
        Self { value: None }
    }
}

impl<T: NdrSerialize + Clone> FullPtrContext<T> {
    /// Sérialise un full pointer avec gestion des alias et du deferral
    ///
    /// # Arguments
    /// * `cursor` - Le curseur NDR
    /// * `ctx` - Contexte pour le suivi des alias
    /// * `ptr_addr` - Adresse du pointeur (pour détecter les alias)
    /// * `is_embedded` - Si true, le référent est deferré (écrit après la structure)
    pub fn serialize_with_context(
        &self,
        cursor: &mut NdrCursor,
        ctx: &mut SerializePtrContext,
        ptr_addr: *const (),
        is_embedded: bool,
    ) -> NdrResult<()> {
        match &self.value {
            Some(val) => {
                if ctx.is_registered(ptr_addr) {
                    // Alias: déjà sérialisé, on n'envoie que l'ID
                    let id = ctx.register_or_get(ptr_addr);
                    cursor.write_pointer_id(id)
                } else {
                    // Premier pointeur: nouvel ID
                    let id = ctx.register_or_get(ptr_addr);
                    cursor.write_pointer_id(id)?;

                    if is_embedded {
                        // Mode embedded: le référent est deferré
                        let mut temp_cursor =
                            NdrCursor::new_writer_with_syntax(*cursor.drep(), cursor.syntax());
                        val.serialize(&mut temp_cursor)?;
                        temp_cursor.flush_deferred()?;
                        cursor.defer_write(temp_cursor.into_inner());
                    } else {
                        // Top-level: inline direct
                        val.serialize(cursor)?;
                    }
                    Ok(())
                }
            }
            None => cursor.write_null_pointer(),
        }
    }
}

// ========== POINTEUR IMBRIQUÉ AVEC DEFERRAL ==========

/// Pointeur imbriqué dans une structure/union/tableau
/// Le référent sera deferré après la structure conteneur
#[derive(Debug, PartialEq, Clone)]
pub struct EmbeddedPtr<T> {
    pub value: Option<T>,
}

impl<T> EmbeddedPtr<T> {
    pub fn some(value: T) -> Self {
        Self { value: Some(value) }
    }

    pub fn none() -> Self {
        Self { value: None }
    }
}

impl<T: NdrSerialize + Clone> NdrSerialize for EmbeddedPtr<T> {
    fn serialize(&self, cursor: &mut NdrCursor) -> NdrResult<()> {
        match &self.value {
            Some(val) => {
                cursor.write_pointer_id(DEFAULT_REFERENT_ID)?;

                // Deferrer le référent
                let mut temp_cursor =
                    NdrCursor::new_writer_with_syntax(*cursor.drep(), cursor.syntax());
                val.serialize(&mut temp_cursor)?;
                temp_cursor.flush_deferred()?;
                cursor.defer_write(temp_cursor.into_inner());
                Ok(())
            }
            None => cursor.write_null_pointer(),
        }
    }
}

impl<T: NdrDeserialize> NdrDeserialize for EmbeddedPtr<T> {
    fn deserialize(cursor: &mut NdrCursor) -> NdrResult<Self> {
        let id = cursor.read_pointer_value()?;
        if id == u64::from(POINTER_NULL) {
            Ok(EmbeddedPtr::none())
        } else {
            // Pour la désérialisation, le référent est après la structure
            // On le lira plus tard via un contexte
            Ok(EmbeddedPtr::some(T::deserialize(cursor)?))
        }
    }
}

// ========== HELPER POUR LES STRUCTURES AVEC POINTEURS ==========

/// Helper pour gérer le deferral dans les structures
pub struct DeferralWriter {
    deferred: Vec<Vec<u8>>,
}

impl DeferralWriter {
    pub fn new() -> Self {
        Self {
            deferred: Vec::new(),
        }
    }

    pub fn add(&mut self, data: Vec<u8>) {
        self.deferred.push(data);
    }

    pub fn write_all(&self, cursor: &mut NdrCursor) -> NdrResult<()> {
        for data in &self.deferred {
            cursor.write_bytes(data)?;
        }
        Ok(())
    }

    pub fn is_empty(&self) -> bool {
        self.deferred.is_empty()
    }

    pub fn clear(&mut self) {
        self.deferred.clear();
    }
}

impl Default for DeferralWriter {
    fn default() -> Self {
        Self::new()
    }
}

// ========== TESTS ==========

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::NdrCursor;
    use crate::drep::{DataRepresentation, TransferSyntax};

    fn create_cursor(buf: &mut [u8]) -> NdrCursor<'_> {
        NdrCursor::new(buf, DataRepresentation::windows_default())
    }

    #[test]
    fn test_ref_ptr() {
        let mut buf = [0u8; 32];
        let mut cursor = create_cursor(&mut buf);

        let original = RefPtr::new(42u32);
        original.serialize(&mut cursor).unwrap();

        cursor.reset_position();
        let deserialized = RefPtr::<u32>::deserialize(&mut cursor).unwrap();
        assert_eq!(original, deserialized);
    }

    #[test]
    fn test_unique_ptr_some() {
        let mut buf = [0u8; 32];
        let mut cursor = create_cursor(&mut buf);

        let original = UniquePtr::some(42u32);
        original.serialize(&mut cursor).unwrap();

        cursor.reset_position();
        let deserialized = UniquePtr::<u32>::deserialize(&mut cursor).unwrap();
        assert_eq!(original, deserialized);
    }

    #[test]
    fn test_unique_ptr_none() {
        let mut buf = [0u8; 32];
        let mut cursor = create_cursor(&mut buf);

        let original: UniquePtr<u32> = UniquePtr::none();
        original.serialize(&mut cursor).unwrap();

        cursor.reset_position();
        let deserialized = UniquePtr::<u32>::deserialize(&mut cursor).unwrap();
        assert_eq!(original, deserialized);
    }

    #[test]
    fn test_full_ptr_simple() {
        let mut buf = [0u8; 32];
        let mut cursor = create_cursor(&mut buf);

        let original = FullPtr::some(42u32);
        original.serialize(&mut cursor).unwrap();

        cursor.reset_position();
        let deserialized = FullPtr::<u32>::deserialize(&mut cursor).unwrap();
        assert_eq!(original, deserialized);
    }

    #[test]
    fn test_full_ptr_with_context_alias() {
        let mut ctx = SerializePtrContext::new();
        let mut buf = [0u8; 64];
        let mut cursor = create_cursor(&mut buf);

        let data = 42u32;
        let ptr1 = &data as *const u32 as *const ();
        let ptr2 = &data as *const u32 as *const (); // alias

        let ptr = FullPtrContext::some(data);

        // Premier pointeur (top-level)
        ptr.serialize_with_context(&mut cursor, &mut ctx, ptr1, false)
            .unwrap();
        let pos_after_first = cursor.position();

        // Second pointeur (alias)
        ptr.serialize_with_context(&mut cursor, &mut ctx, ptr2, false)
            .unwrap();
        let pos_after_second = cursor.position();

        // Premier: ID(4) + data(4) = 8 octets
        // Second: seulement ID(4) = 4 octets
        assert_eq!(pos_after_second - pos_after_first, 4);

        // Vérifier le contenu
        cursor.reset_position();
        let first_id = cursor.read_u32().unwrap();
        assert_eq!(first_id, 1);
        let first_val = cursor.read_u32().unwrap();
        assert_eq!(first_val, 42);

        let second_id = cursor.read_u32().unwrap();
        assert_eq!(second_id, 1);
    }

    #[test]
    fn test_full_ptr_embedded_with_deferral() {
        let mut ctx = SerializePtrContext::new();
        let mut buf = [0u8; 128];
        let mut cursor = create_cursor(&mut buf);

        let data = 42u32;
        let ptr_addr = &data as *const u32 as *const ();
        let ptr = FullPtrContext::some(data);

        // Sérialiser en mode embedded
        ptr.serialize_with_context(&mut cursor, &mut ctx, ptr_addr, true)
            .unwrap();

        // Un embedded pointer écrit un placeholder (4 octets)
        assert_eq!(cursor.position(), 4);

        // Une donnée a été deferrée
        assert_eq!(cursor.deferred_queue().len(), 1);

        // Flush les données deferrées
        cursor.flush_deferred().unwrap();

        // Après flush, la queue est vide
        assert_eq!(cursor.deferred_queue().len(), 0);
    }

    #[test]
    fn test_embedded_ptr() {
        let mut buf = [0u8; 128];
        let mut cursor = create_cursor(&mut buf);

        let original = EmbeddedPtr::some(42u32);
        original.serialize(&mut cursor).unwrap();

        // Embedded pointer: placeholder (4 octets) + defer dans la queue
        assert_eq!(cursor.position(), 4);
        assert_eq!(cursor.deferred_queue().len(), 1);

        // Flush les données deferrées
        cursor.flush_deferred().unwrap();

        // Après flush, la queue est vide
        assert_eq!(cursor.deferred_queue().len(), 0);
    }

    #[test]
    fn test_deferral_writer() {
        let mut writer = DeferralWriter::new();
        let mut buf = [0u8; 64];
        let mut cursor = create_cursor(&mut buf);

        writer.add(vec![0xAA, 0xBB, 0xCC, 0xDD]);
        writer.add(vec![0xEE, 0xFF, 0x00, 0x11]);

        // Écrire des données normales
        cursor.write_u32(0x12345678).unwrap();

        // Écrire les données deferrées
        writer.write_all(&mut cursor).unwrap();

        assert_eq!(cursor.position(), 4 + 8);
    }

    #[test]
    fn test_ndr64_unique_ptr_wire_format() {
        let mut cursor = NdrCursor::new_writer_with_syntax(
            DataRepresentation::windows_default(),
            TransferSyntax::Ndr64,
        );

        UniquePtr::some(0x11223344u32)
            .serialize(&mut cursor)
            .unwrap();

        assert_eq!(
            cursor.into_inner(),
            vec![
                1, 0, 0, 0, 0, 0, 0, 0, // non-null pointer value
                0x44, 0x33, 0x22, 0x11,
            ]
        );
    }

    #[test]
    fn test_ndr64_embedded_ptr_defers_referent() {
        let mut cursor = NdrCursor::new_writer_with_syntax(
            DataRepresentation::windows_default(),
            TransferSyntax::Ndr64,
        );

        EmbeddedPtr::some(0x11223344u32)
            .serialize(&mut cursor)
            .unwrap();
        cursor.flush_deferred().unwrap();

        assert_eq!(
            cursor.into_inner(),
            vec![
                0, 0, 2, 0, 0, 0, 0, 0, // default referent id
                0x44, 0x33, 0x22, 0x11,
            ]
        );
    }
}
